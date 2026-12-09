// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// Observe the signed, foreground Outlook application through public macOS APIs on a clean CI runner.
import AppKit
import ApplicationServices
import ImageIO

let bundle = "com.microsoft.Outlook"
func app() -> NSRunningApplication? { NSRunningApplication.runningApplications(withBundleIdentifier: bundle).first }

func attribute(_ element: AXUIElement, _ name: CFString) -> CFTypeRef? {
    var result: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name, &result) == .success else { return nil }
    return result
}

func elements(_ element: AXUIElement, _ name: CFString) -> [AXUIElement] {
    attribute(element, name) as? [AXUIElement] ?? []
}

func describe(_ element: AXUIElement) -> [String: String] {
    let role = attribute(element, kAXRoleAttribute as CFString) as? String ?? ""
    var item = ["role": role]
    for (key, ax) in [("title", kAXTitleAttribute), ("description", kAXDescriptionAttribute)] {
        if let text = attribute(element, ax as CFString) as? String, !text.isEmpty { item[key] = String(text.prefix(240)) }
    }
    // Read visible static captions only. Editable fields and secure text fields are never read.
    if role == "AXStaticText", let text = attribute(element, kAXValueAttribute as CFString) as? String {
        item["caption"] = String(text.prefix(240))
    }
    return item
}

func descendants(_ roots: [AXUIElement]) -> [AXUIElement] {
    var queue = roots
    var index = 0
    var seen = Set<CFHashCode>()
    var result: [AXUIElement] = []
    while index < queue.count && result.count < 1500 {
        let element = queue[index]
        index += 1
        guard seen.insert(CFHash(element)).inserted else { continue }
        result.append(element)
        queue += elements(element, kAXChildrenAttribute as CFString)
    }
    return result
}

func appElement() -> AXUIElement? { app().map { AXUIElementCreateApplication($0.processIdentifier) } }
func windowsAX() -> [AXUIElement] { appElement().map { elements($0, kAXWindowsAttribute as CFString) } ?? [] }

func windowsCG() -> [[String: Any]] {
    guard let pid = app()?.processIdentifier,
          let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else { return [] }
    return info.compactMap { row in
        guard row[kCGWindowOwnerPID as String] as? Int32 == pid, row[kCGWindowLayer as String] as? Int == 0,
              let id = row[kCGWindowNumber as String] as? Int,
              let bounds = row[kCGWindowBounds as String] as? [String: NSNumber],
              (bounds["Width"]?.doubleValue ?? 0) > 160, (bounds["Height"]?.doubleValue ?? 0) > 90 else { return nil }
        return ["id": id, "bounds": bounds, "title": row[kCGWindowName as String] as? String ?? ""]
    }
}

func press(_ choices: Set<String>, in nodes: [AXUIElement], roles: Set<String>) -> Bool {
    for node in nodes {
        let info = describe(node)
        guard roles.contains(info["role"] ?? ""), (attribute(node, kAXEnabledAttribute as CFString) as? Bool) != false else { continue }
        let names = [info["title"], info["description"]].compactMap { $0?.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() }
        guard let label = names.first(where: { choices.contains($0) }) else { continue }
        if AXUIElementPerformAction(node, kAXPressAction as CFString) == .success { print("Pressed \(label)"); return true }
    }
    return false
}

func writeJSON(_ object: [String: Any]) throws {
    let data = try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys])
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write(Data("\n".utf8))
}

let args = Array(CommandLine.arguments.dropFirst())
switch args.first {
case "appearance":
    let dark = args.last == "dark"
    if dark {
        UserDefaults.standard.setPersistentDomain(
            (UserDefaults.standard.persistentDomain(forName: UserDefaults.globalDomain) ?? [:]).merging(["AppleInterfaceStyle": "Dark"]) { _, new in new },
            forName: UserDefaults.globalDomain)
    } else {
        var domain = UserDefaults.standard.persistentDomain(forName: UserDefaults.globalDomain) ?? [:]
        domain.removeValue(forKey: "AppleInterfaceStyle")
        UserDefaults.standard.setPersistentDomain(domain, forName: UserDefaults.globalDomain)
    }
    UserDefaults.standard.synchronize()
    DistributedNotificationCenter.default().postNotificationName(Notification.Name("AppleInterfaceThemeChangedNotification"), object: nil, userInfo: nil, deliverImmediately: true)
case "quit":
    if let current = app() {
        current.terminate()
        for _ in 0..<20 where !current.isTerminated { Thread.sleep(forTimeInterval: 0.25) }
        if !current.isTerminated { current.forceTerminate(); Thread.sleep(forTimeInterval: 1) }
    }
case "inspect":
    let menus = appElement().flatMap { attribute($0, kAXMenuBarAttribute as CFString) }
    let menuNames: [String]
    if let menus {
        menuNames = elements(menus as! AXUIElement, kAXChildrenAttribute as CFString).compactMap { describe($0)["title"] }
    } else { menuNames = [] }
    try writeJSON(["accessibilityTrusted": AXIsProcessTrusted(), "screenCaptureAuthorized": CGPreflightScreenCaptureAccess(),
                   "requestedAppearance": UserDefaults.standard.string(forKey: "AppleInterfaceStyle") ?? "Light",
                   "windows": windowsCG(), "controls": descendants(windowsAX()).map(describe), "menus": menuNames])
case "skip":
    let skip = ["skip", "skip for now", "not now", "maybe later", "continue without an account", "continue without signing in", "start using outlook"]
    if !press(Set(skip), in: descendants(windowsAX()), roles: ["AXButton", "AXLink"]) {
        print("No enabled skip or offline action was available through accessibility.")
        exit(1)
    }
case "settings":
    guard let root = appElement(), let raw = attribute(root, kAXMenuBarAttribute as CFString) else { print("Outlook menu unavailable."); exit(1) }
    let menus = elements(raw as! AXUIElement, kAXChildrenAttribute as CFString)
    guard let menu = menus.first(where: { ["outlook", "microsoft outlook"].contains(describe($0)["title"]?.lowercased() ?? "") }) else {
        print("Outlook application menu unavailable."); exit(1)
    }
    guard AXUIElementPerformAction(menu, kAXPressAction as CFString) == .success else { print("Outlook application menu could not open."); exit(1) }
    Thread.sleep(forTimeInterval: 0.4)
    if !press(["settings…", "settings...", "preferences…", "preferences...", "settings", "preferences"], in: descendants([menu]), roles: ["AXMenuItem"]) {
        print("Settings/Preferences unavailable or disabled on the current screen."); exit(1)
    }
case "reading":
    if !press(["reading"], in: descendants(windowsAX()), roles: ["AXButton", "AXLink", "AXRadioButton"]) {
        print("Reading category unavailable."); exit(1)
    }
case "pixels":
    guard let file = args.last, let img = NSImage(contentsOfFile: file),
          let tiff = img.tiffRepresentation, let rep = NSBitmapImageRep(data: tiff),
          rep.pixelsWide > 160 && rep.pixelsHigh > 90 else { exit(1) }
    var colors = Set<Int>()
    for y in stride(from: 0, to: rep.pixelsHigh, by: max(1, rep.pixelsHigh/100)) {
        for x in stride(from: 0, to: rep.pixelsWide, by: max(1, rep.pixelsWide/100)) {
            guard let c = rep.colorAt(x: x, y: y)?.usingColorSpace(.deviceRGB) else { continue }
            colors.insert((Int(c.redComponent*255)<<16) | (Int(c.greenComponent*255)<<8) | Int(c.blueComponent*255))
        }
    }
    print("\(URL(fileURLWithPath: file).lastPathComponent): \(rep.pixelsWide)×\(rep.pixelsHigh), \(colors.count) sampled colors")
    if colors.count < 4 { exit(1) }
default: exit(2)
}
