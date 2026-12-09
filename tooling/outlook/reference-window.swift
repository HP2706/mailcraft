// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
// Observe the signed, foreground Outlook application through public macOS APIs on a clean CI runner.
import AppKit
import ApplicationServices
import ImageIO
import ScreenCaptureKit
import Vision
import Carbon.HIToolbox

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
    for (key, ax) in [("title", kAXTitleAttribute), ("description", kAXDescriptionAttribute), ("subrole", kAXSubroleAttribute)] {
        if let text = attribute(element, ax as CFString) as? String, !text.isEmpty { item[key] = String(text.prefix(240)) }
    }
    if ["AXRadioButton", "AXCheckBox"].contains(role), let value = attribute(element, kAXValueAttribute as CFString) as? Int {
        item["value"] = String(value)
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

// WindowServer returns front-to-back, in global points measured from the top left.
struct ObservedWindow {
    let id: CGWindowID
    let bounds: CGRect
    let title: String

    var geometry: [String: CGFloat] {
        ["X": bounds.minX, "Y": bounds.minY, "Width": bounds.width, "Height": bounds.height]
    }
}

func visibleWindows(pid: pid_t) -> [ObservedWindow] {
    guard let rows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] else { return [] }
    return rows.compactMap { row in
        guard row[kCGWindowOwnerPID as String] as? Int32 == pid, row[kCGWindowLayer as String] as? Int == 0,
              let id = row[kCGWindowNumber as String] as? UInt32, id != kCGNullWindowID,
              (row[kCGWindowAlpha as String] as? CGFloat ?? 1) > 0,
              let geometry = row[kCGWindowBounds as String] as? [String: NSNumber],
              let bounds = CGRect(dictionaryRepresentation: geometry as CFDictionary),
              bounds.width > 160, bounds.height > 90 else { return nil }
        return ObservedWindow(id: id, bounds: bounds, title: row[kCGWindowName as String] as? String ?? "")
    }
}

func windowsCG() -> [[String: Any]] {
    guard let pid = app()?.processIdentifier else { return [] }
    return visibleWindows(pid: pid).map { ["id": $0.id, "bounds": $0.geometry, "title": $0.title] }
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

// Opening a menu bar item makes AppKit populate its menu. Query the menu and submenu
// trees without invoking any commands, including disabled items and separator rows.
func menuEntries(_ menu: AXUIElement, depth: Int = 0) -> [[String: Any]] {
    guard depth < 8 else { return [] }
    return elements(menu, kAXChildrenAttribute as CFString).prefix(250).map { node in
        let info = describe(node)
        var record: [String: Any] = ["role": info["role"] ?? "", "label": info["title"] ?? "",
                                     "enabled": (attribute(node, kAXEnabledAttribute as CFString) as? Bool) ?? false]
        if let mark = attribute(node, kAXMenuItemMarkCharAttribute as CFString) as? String { record["mark"] = mark }
        let char = attribute(node, kAXMenuItemCmdCharAttribute as CFString) as? String ?? ""
        let glyph = attribute(node, kAXMenuItemCmdGlyphAttribute as CFString) as? Int ?? 0
        let key = attribute(node, kAXMenuItemCmdVirtualKeyAttribute as CFString) as? Int
        if !char.isEmpty || glyph != 0 || key != nil {
            let mods = attribute(node, kAXMenuItemCmdModifiersAttribute as CFString) as? Int ?? 0
            let names = [(mods & 8 == 0, "command"), (mods & 4 != 0, "control"), (mods & 2 != 0, "option"), (mods & 1 != 0, "shift")]
            var shortcut: [String: Any] = ["character": char, "glyph": glyph, "modifiers": names.filter { $0.0 }.map { $0.1 }]
            if let key { shortcut["virtualKey"] = key }
            record["shortcut"] = shortcut
        }
        let nested = elements(node, kAXChildrenAttribute as CFString).filter { describe($0)["role"] == "AXMenu" }
        if !nested.isEmpty { record["submenu"] = nested.flatMap { menuEntries($0, depth: depth+1) } }
        return record
    }
}

func writeJSON(_ object: [String: Any]) throws {
    let data = try JSONSerialization.data(withJSONObject: object, options: [.prettyPrinted, .sortedKeys])
    FileHandle.standardOutput.write(data)
    FileHandle.standardOutput.write(Data("\n".utf8))
}

struct CaptureFailure: Error {
    let reason: String
    let details: [String: Any]
    let code: Int32

    init(_ reason: String, _ details: [String: Any] = [:], code: Int32 = 1) {
        self.reason = reason
        self.details = details
        self.code = code
    }
}

struct SampledPixels {
    let width: Int, height: Int, colors: Int
    var json: [String: Int] { ["width": width, "height": height, "sampledColors": colors] }
}

// Inspect decoded PNG pixels before publishing the frame. Transparent shadow and rounded corners
// cannot make an empty window count as a useful screenshot.
func sampledPixels(_ url: URL) throws -> SampledPixels {
    guard let source = CGImageSourceCreateWithURL(url as CFURL, nil), CGImageSourceGetType(source) as String? == "public.png",
          let image = CGImageSourceCreateImageAtIndex(source, 0, nil), image.width > 160, image.height > 90 else {
        throw CaptureFailure("invalid-window-png")
    }
    let rep = NSBitmapImageRep(cgImage: image)
    var colors = Set<Int>()
    for y in stride(from: 0, to: image.height, by: max(1, image.height / 100)) {
        for x in stride(from: 0, to: image.width, by: max(1, image.width / 100)) {
            guard let c = rep.colorAt(x: x, y: y)?.usingColorSpace(.deviceRGB), c.alphaComponent > 0.9 else { continue }
            colors.insert((Int(c.redComponent * 255) << 16) | (Int(c.greenComponent * 255) << 8) | Int(c.blueComponent * 255))
        }
    }
    let pixels = SampledPixels(width: image.width, height: image.height, colors: colors.count)
    guard colors.count >= 4 else { throw CaptureFailure("blank-window-png", ["pixels": pixels.json]) }
    return pixels
}

// AX main-window bounds disambiguate normal windows belonging to one PID. A runner without
// accessibility permission can still capture a unique window or supply its observed ID.
func mainWindowBounds(pid: pid_t) -> CGRect? {
    guard AXIsProcessTrusted(), let window = attribute(AXUIElementCreateApplication(pid), kAXMainWindowAttribute as CFString),
          CFGetTypeID(window) == AXUIElementGetTypeID() else { return nil }
    return boundsAX(window as! AXUIElement)
}

func boundsAX(_ element: AXUIElement) -> CGRect? {
    guard let rawPosition = attribute(element, kAXPositionAttribute as CFString),
          let rawSize = attribute(element, kAXSizeAttribute as CFString),
          CFGetTypeID(rawPosition) == AXValueGetTypeID(), CFGetTypeID(rawSize) == AXValueGetTypeID() else { return nil }
    var position = CGPoint.zero, size = CGSize.zero
    guard AXValueGetValue(rawPosition as! AXValue, .cgPoint, &position),
          AXValueGetValue(rawSize as! AXValue, .cgSize, &size) else { return nil }
    return CGRect(origin: position, size: size)
}

func captureWindow(_ arguments: [String]) async throws -> [String: Any] {
    let usage = "capture --pid PID --output NEW.png [--width POINTS --height POINTS] [--window-id ID | --title TITLE]"
    var options: [String: String] = [:]
    var args = arguments.makeIterator()
    while let name = args.next() {
        guard ["--pid", "--output", "--width", "--height", "--window-id", "--title"].contains(name),
              options[name] == nil, let value = args.next() else { throw CaptureFailure(usage, code: 2) }
        options[name] = value
    }
    guard let pid = Int32(options["--pid"] ?? ""), pid > 0, let path = options["--output"], !path.isEmpty else {
        throw CaptureFailure(usage, code: 2)
    }
    func positive(_ key: String) throws -> Int? {
        guard let value = options[key] else { return nil }
        guard let number = Int(value), number > 0 else { throw CaptureFailure(usage, code: 2) }
        return number
    }
    let width = try positive("--width"), height = try positive("--height"), requestedID = try positive("--window-id")
    let title = options["--title"]
    guard title?.isEmpty != true, title == nil || requestedID == nil else { throw CaptureFailure(usage, code: 2) }
    let out = URL(fileURLWithPath: path)
    guard (width == nil) == (height == nil), out.pathExtension.lowercased() == "png" else { throw CaptureFailure(usage, code: 2) }
    let files = FileManager.default
    guard !files.fileExists(atPath: out.path) else { throw CaptureFailure("output-already-exists", code: 2) }
    var evidence: [String: Any] = ["pid": pid, "capture": "macos-window", "decorations": true, "shadow": false]
    if let width, let height { evidence["requestedPoints"] = ["width": width, "height": height] }
    if let requestedID { evidence["requestedWindowID"] = requestedID }
    if let title { evidence["requestedTitle"] = title }
    guard CGPreflightScreenCaptureAccess() else { throw CaptureFailure("screen-recording-not-authorized", evidence, code: 3) }
    let windows = visibleWindows(pid: pid)
    evidence["visibleWindows"] = windows.map { ["id": $0.id, "bounds": $0.geometry] as [String: Any] }
    var candidates = windows.filter { row in
        (requestedID == nil || requestedID == Int(row.id)) && (title == nil || title == row.title) &&
        (width == nil || (row.bounds.width == CGFloat(width ?? 0) && row.bounds.height == CGFloat(height ?? 0)))
    }
    if candidates.count > 1, requestedID == nil, title == nil, let main = mainWindowBounds(pid: pid) {
        candidates = candidates.filter { $0.bounds == main }
        evidence["selection"] = "accessibility-main-window"
    } else {
        evidence["selection"] = title != nil ? "exact-title" : (requestedID == nil ? "unique-visible-window" : "requested-window-id")
    }
    guard candidates.count == 1, let window = candidates.first else {
        throw CaptureFailure(candidates.isEmpty ? "no-matching-visible-window" : "multiple-matching-windows-specify-window-id", evidence)
    }
    evidence["windowID"] = window.id
    evidence["title"] = window.title
    evidence["bounds"] = window.geometry
    // NSScreen uses bottom-left points, WindowServer uses top-left points. CGDisplayBounds gives
    // the latter for the exact display associated with each backing scale.
    let displays = NSScreen.screens.compactMap { screen -> (CGFloat, CGFloat)? in
        guard let number = screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber else { return nil }
        let visible = CGDisplayBounds(CGDirectDisplayID(number.uint32Value)).intersection(window.bounds)
        guard !visible.isNull && !visible.isEmpty else { return nil }
        return (visible.width * visible.height, screen.backingScaleFactor)
    }
    guard let display = displays.max(by: { $0.0 < $1.0 }) else { throw CaptureFailure("window-outside-displays", evidence) }
    let scale = display.1
    evidence["backingScale"] = scale
    let tmp = out.deletingLastPathComponent().appendingPathComponent(".capture-" + UUID().uuidString + ".png")
    defer { try? files.removeItem(at: tmp) }
    guard #available(macOS 14.0, *) else { throw CaptureFailure("requires-screencapturekit-still-images", evidence) }
    let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
    guard let source = content.windows.first(where: { $0.windowID == window.id && $0.owningApplication?.processID == pid }) else {
        throw CaptureFailure("window-not-shareable", evidence)
    }
    let filter = SCContentFilter(desktopIndependentWindow: source)
    let configuration = SCStreamConfiguration()
    configuration.width = Int((window.bounds.width * scale).rounded())
    configuration.height = Int((window.bounds.height * scale).rounded())
    configuration.showsCursor = false
    configuration.ignoreShadowsSingleWindow = true
    let image = try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: configuration)
    guard let destination = CGImageDestinationCreateWithURL(tmp as CFURL, "public.png" as CFString, 1, nil) else {
        throw CaptureFailure("could-not-create-image-destination", evidence)
    }
    CGImageDestinationAddImage(destination, image, nil)
    guard CGImageDestinationFinalize(destination) else { throw CaptureFailure("could-not-encode-png", evidence) }
    guard visibleWindows(pid: pid).contains(where: { $0.id == window.id && $0.bounds == window.bounds }) else {
        throw CaptureFailure("window-changed-during-capture", evidence)
    }
    let pixels: SampledPixels
    do { pixels = try sampledPixels(tmp) } catch let failure as CaptureFailure {
        throw CaptureFailure(failure.reason, evidence.merging(failure.details) { _, value in value })
    }
    evidence["pixels"] = pixels.json
    guard pixels.width == Int((window.bounds.width * scale).rounded()), pixels.height == Int((window.bounds.height * scale).rounded()) else {
        throw CaptureFailure("pixels-disagree-with-window-bounds-and-scale", evidence)
    }
    try files.moveItem(at: tmp, to: out)
    evidence["status"] = "captured"
    evidence["file"] = out.lastPathComponent
    return evidence
}

// AXPress can expose a populated submenu without putting it on the display. For visual
// evidence, use the actual menu-bar item's screen position and open it as a user would.
func clickMenuBarItem(_ item: AXUIElement, pid: pid_t) -> Bool {
    guard NSRunningApplication(processIdentifier: pid)?.isActive == true, let box = boundsAX(item),
          box.width > 0 && box.height > 0, CGPreflightPostEventAccess() else { return false }
    let center = CGPoint(x: box.midX, y: box.midY)
    for type in [CGEventType.mouseMoved, .leftMouseDown, .leftMouseUp] {
        guard let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: center, mouseButton: .left) else { return false }
        event.post(tap: .cghidEventTap)
    }
    return true
}

@available(macOS 15.2, *)
func captureMenu(_ menu: AXUIElement, _ file: URL, pid: pid_t) async throws -> [String: Any] {
    guard NSRunningApplication(processIdentifier: pid)?.isActive == true, CGPreflightScreenCaptureAccess(), let box = boundsAX(menu),
          box.width > 25 && box.height > 15 else { throw CaptureFailure("no-active-menu-bounds") }
    // A display-content filter can omit transient WindowServer layers. Capture the user's
    // composited screen only inside this open menu's accessibility bounds.
    let image = try await SCScreenshotManager.captureImage(in: box)
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .accurate
    request.recognitionLanguages = ["en-US"]
    try VNImageRequestHandler(cgImage: image).perform([request])
    func normalized(_ text: String) -> String {
        text.lowercased().filter { $0.isLetter || $0.isNumber }
    }
    let words = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }.map(normalized)
    let labels = elements(menu, kAXChildrenAttribute as CFString).compactMap { describe($0)["title"] }.filter { normalized($0).count >= 3 }
    let confirmed = labels.filter { label in words.contains { $0.contains(normalized(label)) } }
    // Never label a crop of the underlying app or desktop as a menu image.
    guard Set(confirmed).count >= 2 else { throw CaptureFailure("image-does-not-show-the-open-menu", ["matched": confirmed]) }
    guard !FileManager.default.fileExists(atPath: file.path),
          let dest = CGImageDestinationCreateWithURL(file as CFURL, "public.png" as CFString, 1, nil) else {
        throw CaptureFailure("no-menu-png-destination")
    }
    CGImageDestinationAddImage(dest, image, nil)
    guard CGImageDestinationFinalize(dest) else { throw CaptureFailure("could-not-encode-menu") }
    return ["file": file.lastPathComponent, "width": image.width, "height": image.height,
            "bounds": ["x": box.minX, "y": box.minY, "width": box.width, "height": box.height], "visibleLabels": confirmed]
}

func openOutlookMenu() async throws -> AXUIElement? {
    guard let root = appElement(), let raw = attribute(root, kAXMenuBarAttribute as CFString),
          CFGetTypeID(raw) == AXUIElementGetTypeID() else { return nil }
    let menus = elements(raw as! AXUIElement, kAXChildrenAttribute as CFString)
    guard let menu = menus.first(where: { ["outlook", "microsoft outlook"].contains(describe($0)["title"]?.lowercased() ?? "") }),
          AXUIElementPerformAction(menu, kAXPressAction as CFString) == .success else { return nil }
    try await Task.sleep(nanoseconds: 400_000_000)
    return menu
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
        for _ in 0..<20 where !current.isTerminated { try await Task.sleep(nanoseconds: 250_000_000) }
        if !current.isTerminated { current.forceTerminate(); try await Task.sleep(nanoseconds: 1_000_000_000) }
    }
case "inspect":
    let menus = appElement().flatMap { attribute($0, kAXMenuBarAttribute as CFString) }
    let menuNames: [String]
    if let menus {
        menuNames = elements(menus as! AXUIElement, kAXChildrenAttribute as CFString).compactMap { describe($0)["title"] }
    } else { menuNames = [] }
    try writeJSON(["pid": app()?.processIdentifier ?? 0, "accessibilityTrusted": AXIsProcessTrusted(), "screenCaptureAuthorized": CGPreflightScreenCaptureAccess(),
                   "requestedAppearance": UserDefaults.standard.string(forKey: "AppleInterfaceStyle") ?? "Light",
                   "windows": windowsCG(), "controls": descendants(windowsAX()).map(describe), "menus": menuNames])
case "menus":
    // The signed reference is the default. A caller that launched its own synthetic
    // Mailcraft window can request the identical read-only menu inventory by PID.
    var target = app(), captureDirectory: URL?
    var arguments = args.dropFirst().makeIterator()
    while let argument = arguments.next() {
        if argument == "--pid" {
            guard let raw = arguments.next(), let pid = pid_t(raw), pid > 1,
                  let running = NSRunningApplication(processIdentifier: pid) else { exit(2) }
            target = running
        } else {
            guard !argument.hasPrefix("-"), captureDirectory == nil else { exit(2) }
            captureDirectory = URL(fileURLWithPath: argument)
        }
    }
    guard let running = target, AXIsProcessTrusted(),
          let raw = attribute(AXUIElementCreateApplication(running.processIdentifier), kAXMenuBarAttribute as CFString),
          CFGetTypeID(raw) == AXUIElementGetTypeID() else { exit(1) }
    var results: [[String: Any]] = []
    for item in elements(raw as! AXUIElement, kAXChildrenAttribute as CFString) {
        let label = describe(item)["title"] ?? ""
        guard !label.isEmpty && label != "Apple" else { continue }
        let opened = captureDirectory == nil ? AXUIElementPerformAction(item, kAXPressAction as CFString) == .success : clickMenuBarItem(item, pid: running.processIdentifier)
        try await Task.sleep(nanoseconds: 300_000_000)
        let menus = elements(item, kAXChildrenAttribute as CFString).filter { describe($0)["role"] == "AXMenu" }
        var tree: [String: Any] = ["label": label, "opened": opened, "items": menus.flatMap { menuEntries($0) }]
        if #available(macOS 15.2, *), let directory = captureDirectory, opened, let shown = menus.first {
            let filename = "menu-" + label.lowercased().filter { $0.isLetter } + ".png"
            let path = directory.appendingPathComponent(filename)
            do { tree["capture"] = try await captureMenu(shown, path, pid: running.processIdentifier) }
            catch { tree["captureError"] = String(describing: error) }
        }
        results.append(tree)
        // AXCancel dismisses only this menu, without choosing its highlighted item.
        for menu in menus { _ = AXUIElementPerformAction(menu, kAXCancelAction as CFString) }
    }
    try writeJSON(["scope": "native menu bar", "pid": running.processIdentifier, "bundleID": running.bundleIdentifier ?? "", "menus": results])
case "skip":
    let skip = ["skip", "skip for now", "not now", "maybe later", "continue without an account", "continue without signing in", "start using outlook"]
    if !press(Set(skip), in: descendants(windowsAX()), roles: ["AXButton", "AXLink"]) {
        print("No enabled skip or offline action was available through accessibility.")
        exit(1)
    }
case "settings":
    guard let menu = try await openOutlookMenu() else { print("Outlook application menu unavailable."); exit(1) }
    if !press(["settings…", "settings...", "preferences…", "preferences...", "settings", "preferences"], in: descendants([menu]), roles: ["AXMenuItem"]) {
        print("Settings/Preferences unavailable or disabled on the current screen."); exit(1)
    }
case "theme":
    guard let name = args.dropFirst().first, ["Light","Dark"].contains(name),
          let window = windowsAX().first(where: { describe($0)["title"] == "Appearance" }),
          let radio = descendants([window]).first(where: {
              let item = describe($0)
              return item["role"] == "AXRadioButton" && item["description"] == name
          }) else { print("Appearance radio unavailable."); exit(1) }
    if (attribute(radio, kAXValueAttribute as CFString) as? Int) != 1 {
        guard AXUIElementPerformAction(radio, kAXPressAction as CFString) == .success else { exit(1) }
    }
    try await Task.sleep(nanoseconds: 1_000_000_000)
    guard (attribute(radio, kAXValueAttribute as CFString) as? Int) == 1 else { print("Unconfirmed Outlook theme: \(name)"); exit(1) }
    print("Confirmed Outlook Appearance radio: \(name)")
case "close-settings":
    guard let title = windowsCG().first?["title"] as? String, !["", "Untitled", "Add Account"].contains(title),
          let window = windowsAX().first(where: { describe($0)["title"] == title }),
          let button = attribute(window, kAXCloseButtonAttribute as CFString), CFGetTypeID(button) == AXUIElementGetTypeID(),
          AXUIElementPerformAction(button as! AXUIElement, kAXPressAction as CFString) == .success else { exit(1) }
case "escape-setup":
    guard windowsCG().first?["title"] as? String == "Add Account", let instance = app(), instance.isActive,
          descendants(windowsAX()).contains(where: { describe($0)["role"] == "AXSheet" }) else { exit(1) }
    // Standard user-level Escape key, targeted only at the frontmost Outlook account sheet.
    for down in [true, false] {
        CGEvent(keyboardEventSource: nil, virtualKey: CGKeyCode(kVK_Escape), keyDown: down)?.postToPid(instance.processIdentifier)
    }
    try await Task.sleep(nanoseconds: 700_000_000)
    print(windowsCG().contains(where: { $0["title"] as? String == "Add Account" }) ? "Escape left Add Account open." : "Escape dismissed Add Account.")
case "offline":
    guard windowsCG().contains(where: { $0["title"] as? String == "Add Account" }),
          let menu = try await openOutlookMenu() else { exit(1) }
    if !press(["work offline"], in: descendants([menu]), roles: ["AXMenuItem"]) { print("Work Offline unavailable."); exit(1) }
case "category":
    guard let name = args.dropFirst().first,
          let sidebar = descendants(windowsAX()).first(where: {
              let item = describe($0)
              return item["role"] == "AXOutline" && item["description"] == "Sidebar"
          }),
          let row = elements(sidebar, kAXRowsAttribute as CFString).first(where: { element in
              descendants([element]).contains { describe($0)["caption"] == name }
          }) else { print("Settings row unavailable: \(args.last ?? "")"); exit(1) }
    let select = AXUIElementSetAttributeValue(sidebar, kAXSelectedRowsAttribute as CFString, [row] as CFArray)
    if select != .success && AXUIElementSetAttributeValue(row, kAXSelectedAttribute as CFString, kCFBooleanTrue) != .success &&
        AXUIElementPerformAction(row, kAXPressAction as CFString) != .success {
        print("Settings row could not be selected: \(name)")
        exit(1)
    }
    for _ in 0..<12 {
        if windowsCG().first?["title"] as? String == name { print("Opened Settings > \(name)"); exit(0) }
        try await Task.sleep(nanoseconds: 200_000_000)
    }
    // Some labels and pane titles differ. A selected sidebar row and a change to the
    // foreground settings pane are independent evidence. The shell saves its actual title.
    let actual = windowsCG().first?["title"] as? String ?? ""
    if (attribute(row, kAXSelectedAttribute as CFString) as? Bool) == true &&
        !actual.isEmpty && !["Add Account","Untitled"].contains(actual) {
        print("Selected Settings > \(name); window title: \(actual)")
        exit(0)
    }
    print("Selected \(name) without a confirmed pane; window title: \(actual)")
    exit(1)
case "pixels":
    guard args.count == 2, let pixels = try? sampledPixels(URL(fileURLWithPath: args[1])) else { exit(1) }
    try writeJSON(pixels.json)
case "capture":
    do {
        try writeJSON(await captureWindow(Array(args.dropFirst())))
    } catch let problem as CaptureFailure {
        try writeJSON(problem.details.merging(["status": "unavailable", "reason": problem.reason]) { _, new in new })
        exit(problem.code)
    } catch {
        try writeJSON(["status": "unavailable", "reason": error.localizedDescription])
        exit(1)
    }
#if OUTLOOK_DIRECT_IMAP
case "direct-imap":
    guard args.count == 2 else { exit(2) }
    try await probeDirectIMAP(URL(fileURLWithPath: args[1]))
#endif
default: exit(2)
}
