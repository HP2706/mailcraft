// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// The signed Outlook's Add Account sheet on a disposable hosted runner.
import AppKit
import ApplicationServices

func onboardingControls() -> [AXUIElement] {
    let windows = windowsAX()
    let sheets = descendants(windows).filter { describe($0)["role"] == "AXSheet" }
    if sheets.count == 1 { return descendants(sheets) }
    let named = windows.filter { describe($0)["title"]?.lowercased() == "add account" }
    return named.count == 1 ? descendants(named) : []
}

func onboardingLabel(_ node: AXUIElement) -> String {
    let fields = describe(node)
    return (fields["title"] ?? fields["description"] ?? fields["caption"] ?? "").lowercased()
}

func probeDirectIMAP(_ out: URL) async throws {
    guard let outlook = app() else { throw CaptureFailure("outlook-not-running") }
    var steps: [String] = []
    func save(_ name: String, _ value: [String: Any]) throws {
        let json = try JSONSerialization.data(withJSONObject: value, options: [.prettyPrinted, .sortedKeys])
        try json.write(to: out.appendingPathComponent(name + ".json"), options: .atomic)
    }
    func finish(_ reason: String) throws {
        try save("imap-result", ["stopped": reason, "steps": steps])
    }
    func snapshot(_ name: String) async throws {
        let controls = onboardingControls().map(describe)
        let visible = windowsCG()
        try save("imap-" + name, ["steps": steps, "controls": controls, "windows": visible])
        guard outlook.isActive, let window = visible.first, let id = window["id"] else { return }
        do {
            let capture = try await captureWindow(["--pid", String(outlook.processIdentifier), "--window-id", String(describing: id),
                                                   "--output", out.appendingPathComponent("imap-" + name + ".png").path])
            try save("imap-" + name + "-capture", capture)
        } catch let failure as CaptureFailure {
            try save("imap-" + name + "-capture", ["status": "unavailable", "reason": failure.reason])
        }
    }
    func waitForUI() async throws { try await Task.sleep(nanoseconds: 1_500_000_000) }
    guard AXIsProcessTrusted(), CGPreflightScreenCaptureAccess(), outlook.isActive else {
        try finish("outlook-focus-or-OS-permission-unavailable")
        return
    }
    try await snapshot("start")
    let start = onboardingControls()
    let fields = start.filter { describe($0)["role"] == "AXTextField" && describe($0)["subrole"] != "AXSearchField" }
    guard start.contains(where: { onboardingLabel($0) == "enter your email address" }), fields.count == 1 else {
        try finish("expected-Add-Account-email-field-unavailable")
        return
    }
    let email = "studio@example.test"
    guard AXUIElementSetAttributeValue(fields[0], kAXFocusedAttribute as CFString, kCFBooleanTrue) == .success,
          let down = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: true),
          let up = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: false) else {
        try finish("email-field-focus-unavailable")
        return
    }
    let utf16 = Array(email.utf16)
    down.keyboardSetUnicodeString(stringLength: utf16.count, unicodeString: utf16)
    up.keyboardSetUnicodeString(stringLength: utf16.count, unicodeString: utf16)
    down.postToPid(outlook.processIdentifier)
    up.postToPid(outlook.processIdentifier)
    try await waitForUI()
    guard outlook.isActive,
          attribute(fields[0], kAXValueAttribute as CFString) as? String == email,
          press(["continue"], in: onboardingControls(), roles: ["AXButton"]) else {
        try await snapshot("email-entry")
        try finish("synthetic-email-or-Continue-unavailable")
        return
    }
    steps.append("submitted reserved synthetic email address")
    for iteration in 0..<18 {
        try await waitForUI()
        guard outlook.isActive else { try finish("external-window-or-system-prompt"); return }
        let current = onboardingControls()
        let actionable = current.filter { ["AXButton", "AXLink", "AXCheckBox", "AXSwitch", "AXRadioButton"].contains(describe($0)["role"] ?? "") }
        let cloud = actionable.first { onboardingLabel($0) == "sync with microsoft cloud" }
        let direct = actionable.first { onboardingLabel($0).hasPrefix("sync directly with") }
        let provider = actionable.first { onboardingLabel($0).hasPrefix("not ") && onboardingLabel($0).hasSuffix("?") }
        let imap = actionable.first { onboardingLabel($0) == "imap" }
        var action: AXUIElement?
        var label = ""
        if let direct, !steps.contains("selected direct sync") {
            action = direct
            label = "selected direct sync"
        } else if let cloud, (attribute(cloud, kAXValueAttribute as CFString) as? Int) == 1,
                  !steps.contains("disabled Microsoft Cloud sync") {
            action = cloud
            label = "disabled Microsoft Cloud sync"
        } else if let provider, !steps.contains("opened provider choices") {
            action = provider
            label = "opened provider choices"
        } else if let imap, !steps.contains("selected IMAP provider") {
            action = imap
            label = "selected IMAP provider"
        }
        if let action {
            try await snapshot("choice-" + String(iteration))
            guard AXUIElementPerformAction(action, kAXPressAction as CFString) == .success else {
                try finish("provider-control-unavailable")
                return
            }
            steps.append(label)
            continue
        }
        if iteration >= 5 && !actionable.isEmpty {
            try await snapshot("provider")
            try finish("inspect-provider-screen-for-direct-server-fields")
            return
        }
    }
    try await snapshot("last")
    try finish("direct-server-fields-unavailable")
}
