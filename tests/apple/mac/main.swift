import AppKit
import ApplicationServices

alarm(45)
let pid = pid_t(CommandLine.arguments[1])!
let app = AXUIElementCreateApplication(pid)
guard AXIsProcessTrusted() else { fail("Accessibility permission is required for the Mac UI tests") }
AXUIElementSetMessagingTimeout(app, 2)
AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
let scenario = CommandLine.arguments[2]
switch scenario {
case "gallery":
    try await captureScreen()
case "isolated":
    visible(CommandLine.arguments[3])
    guard !windows().flatMap(elements).flatMap(labels).contains(CommandLine.arguments[4]) else {
        fail("A conversation from the other app instance appeared")
    }
case "read":
    _ = waitFor(CommandLine.arguments[3]) { labels($0).contains(CommandLine.arguments[3]) }
case "press_read":
    let button = waitFor(CommandLine.arguments[3]) { labels($0).contains(CommandLine.arguments[3]) }
    check(AXUIElementPerformAction(button, kAXPressAction as CFString), "press button")
    _ = waitFor(CommandLine.arguments[4]) { labels($0).contains(CommandLine.arguments[4]) }
case "long_history":
    let deadline = Date().addingTimeInterval(15)
    var found = false
    repeat {
        let tree = windows().flatMap(elements)
        let webAreas = tree.filter { role($0) == "AXWebArea" }
        guard webAreas.count < 16 else { fail("Created \(webAreas.count) renderers while opening long history") }
        found = webAreas.contains { area in
            guard let window = attribute(area, kAXWindowAttribute),
                  let areaFrame = frame(area),
                  let windowFrame = frame(window as! AXUIElement),
                  areaFrame.intersects(windowFrame) else { return false }
            return elements(area).contains { labels($0).contains("Latest fixture reply") }
        }
        if found { break }
        try await Task.sleep(for: .milliseconds(30))
    } while Date() < deadline
    guard found else { fail("Latest reply did not appear in a web view") }
case "find":
    visible("Example chat")
    let window = windows().first!
    let close = attribute(window, kAXCloseButtonAttribute) as! AXUIElement
    check(AXUIElementPerformAction(close, kAXPressAction as CFString), "close chat")
    menu("Find…")
    _ = waitFor("focused search field") { element in
        role(element) == "AXTextField" && labels(element).contains("Search titles") && attribute(element, kAXFocusedAttribute) as? Bool == true
    }
    let text = Array("reviewcheck".utf16)
    for down in [true, false] {
        let event = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: down)!
        event.keyboardSetUnicodeString(stringLength: text.count, unicodeString: text)
        event.postToPid(pid)
    }
    visible("reviewcheck")
case "rename_peer":
    visible("Example chat")
    menu("Devices…")
    press("Rename Office Mac")
    let field = waitFor("Device name") { role($0) == "AXTextField" && labels($0).contains("Device name") }
    check(AXUIElementSetAttributeValue(field, kAXFocusedAttribute as CFString, kCFBooleanTrue), "focus device name")
    check(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, "Studio" as CFString), "rename device")
    check(AXUIElementPerformAction(field, kAXConfirmAction as CFString), "confirm device name")
    press("Rename Studio")
    press("Use reported name: Office Mac")
    visible("Rename Office Mac")
case "connection_error":
    visible("Example chat")
    menu("Workspace…")
    press(CommandLine.arguments[3])
    visible("Service fixture is offline")
case "switch_service":
    visible("Example chat")
    menu("Conversation JSON")
    windowCount("Conversation JSON", 1)
    row("Second chat")
    visible("Second chat reply")
    menu("Conversation JSON")
    windowCount("Conversation JSON", 2)
    menu("Workspace…")
    press(CommandLine.arguments[3])
    windowCount("Conversation JSON", 0)
    visible("Second chat reply")
case "layout":
    visible("Example chat")
    menu("Conversation JSON")
    _ = waitFor("JSON containing END_MARKER") { labels($0).contains { $0.contains("END_MARKER") } }
    try await checkRendererLayout(page: URL(fileURLWithPath: CommandLine.arguments[3]), script: URL(fileURLWithPath:"tests/layout/layout.js"))
case "stop":
    visible("First reply")
    menu("Stop Response")
case "select":
    row(CommandLine.arguments[3])
case "switch_workspace":
    menu("Workspace…")
    press(CommandLine.arguments[3])
case "workspace_closed":
    visible(CommandLine.arguments[3])
    guard !windows().flatMap(elements).flatMap(labels).contains("Workspace ID") else { fail("Workspace sheet remained open") }
case "read_without_error":
    visible(CommandLine.arguments[3])
    guard !windows().flatMap(elements).flatMap(labels).contains("Couldn’t stop the response.") else {
        fail("Another conversation's error appeared")
    }
case "chat_error":
    visible("Example chat")
    menu("New Conversation")
    banner(CommandLine.arguments[3])
case "startup_error":
    _ = waitFor("Agent couldn’t start") { labels($0).contains("Agent couldn’t start") }
    _ = waitFor("Try Again") { labels($0).contains("Try Again") }
    let diagnostic = windows().flatMap(elements).flatMap(labels)
    guard !diagnostic.contains(where: { $0.contains("couldn’t be saved") || $0.contains("Not a directory") || $0.contains("os error") }) else {
        fail("A startup diagnostic appeared in the window")
    }
default:
    fail("Unknown scenario: \(scenario)")
}

func windows() -> [AXUIElement] {
    attribute(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
}
func waitFor(_ description: String, matching: (AXUIElement) -> Bool) -> AXUIElement {
    let deadline = Date().addingTimeInterval(15)
    var visible = [String]()
    repeat {
        let tree = (attribute(app, kAXWindowsAttribute) as? [AXUIElement] ?? []).flatMap(elements)
        if let match = tree.first(where: matching) { return match }
        visible = tree.flatMap(labels).filter { !$0.isEmpty }
        Thread.sleep(forTimeInterval: 0.15)
    } while Date() < deadline
    fail("Could not find \(description). Window contains \(visible.prefix(50)).")
}

func elements(_ root: AXUIElement) -> [AXUIElement] {
    var result = [root]
    var index = 0
    while index < result.count {
        result += attribute(result[index], kAXChildrenAttribute) as? [AXUIElement] ?? []
        index += 1
    }
    return result
}

func labels(_ element: AXUIElement) -> [String] {
    [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute, kAXPlaceholderValueAttribute].compactMap {
        attribute(element, $0) as? String
    }
}

func role(_ element: AXUIElement) -> String? { attribute(element, kAXRoleAttribute) as? String }

func attribute(_ element: AXUIElement, _ key: String) -> CFTypeRef? {
    var value: CFTypeRef?
    AXUIElementCopyAttributeValue(element, key as CFString, &value)
    return value
}

func check(_ result: AXError, _ action: String) {
    if result != .success { fail("Could not \(action) (AXError \(result.rawValue)).") }
}

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

func menu(_ title: String) {
    guard let bar = attribute(app, kAXMenuBarAttribute) else { fail("No menu bar") }
    let list = elements(bar as! AXUIElement)
    guard let item = list.first(where: { role($0) == "AXMenuItem" && labels($0).contains(title) }) else {
        fail("Missing menu item \(title). Menu contains \(list.flatMap(labels))")
    }
    check(AXUIElementPerformAction(item, kAXPressAction as CFString), "choose \(title)")
}

func press(_ title: String) {
    let item = waitFor(title) { labels($0).contains(title) && role($0) == "AXButton" }
    check(AXUIElementPerformAction(item, kAXPressAction as CFString), "press \(title)")
}

func row(_ title: String) {
    let item = waitFor(title) { role($0) == "AXRow" && elements($0).contains { labels($0).contains(title) } }
    check(AXUIElementSetAttributeValue(item, kAXSelectedAttribute as CFString, kCFBooleanTrue), "select \(title)")
}

func windowCount(_ title: String, _ count: Int) {
    _ = waitFor("\(count) windows titled \(title)") { _ in windows().filter { labels($0).contains(title) }.count == count }
}

func visible(_ title: String) {
    _ = waitFor(title) { labels($0).contains(title) }
}

func banner(_ text: String) {
    let element = waitFor(text) { labels($0).contains(text) }
    guard let rect = frame(element),
          let parent = attribute(element, kAXWindowAttribute),
          let window = frame(parent as! AXUIElement) else { fail("Banner has no frame") }
    guard rect.minY >= window.minY && rect.minY < window.midY && rect.height > 24 else {
        fail("Expected a wrapped banner near the top of the window. Got \(rect) in \(window)")
    }
}

func frame(_ item: AXUIElement) -> CGRect? {
    var point = CGPoint.zero
    var size = CGSize.zero
    guard let position = attribute(item, kAXPositionAttribute),
          let dimensions = attribute(item, kAXSizeAttribute),
          CFGetTypeID(position) == AXValueGetTypeID(),
          CFGetTypeID(dimensions) == AXValueGetTypeID(),
          AXValueGetValue(position as! AXValue, .cgPoint, &point),
          AXValueGetValue(dimensions as! AXValue, .cgSize, &size) else { return nil }

    return CGRect(origin: point, size: size)
}
