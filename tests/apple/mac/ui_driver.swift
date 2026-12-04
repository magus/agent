import AppKit
import ApplicationServices

let pid = pid_t(CommandLine.arguments[1])!
let app = AXUIElementCreateApplication(pid)

@main
struct UIDriver {
    @MainActor
    static func main() async throws {
        alarm(45)
        guard AXIsProcessTrusted() else {
            fail("Accessibility permission is required for the Mac UI tests")
        }

        AXUIElementSetMessagingTimeout(app, 2)
        AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)

        let scenario = CommandLine.arguments[2]
        switch scenario {
        case "gallery":
            try await capture_screen()
        case "isolated":
            isolated(visible_reply: CommandLine.arguments[3], hidden_reply: CommandLine.arguments[4])
        case "read":
            _ = wait_for(CommandLine.arguments[3]) { labels($0).contains(CommandLine.arguments[3]) }
        case "press_read":
            let button = wait_for(CommandLine.arguments[3]) { labels($0).contains(CommandLine.arguments[3]) }
            check(AXUIElementPerformAction(button, kAXPressAction as CFString), "press button")
            _ = wait_for(CommandLine.arguments[4]) { labels($0).contains(CommandLine.arguments[4]) }
        case "long_history":
            try await long_history()
        case "find":
            find()
        case "rename_peer":
            rename_peer()
        case "connection_error":
            connection_error(workspace: CommandLine.arguments[3])
        case "switch_service":
            switch_service(workspace: CommandLine.arguments[3])
        case "stop":
            stop()
        case "select":
            row(CommandLine.arguments[3])
        case "switch_workspace":
            menu("Workspace…")
            press(CommandLine.arguments[3])
        case "workspace_closed":
            workspace_closed(reply: CommandLine.arguments[3])
        case "read_without_error":
            read_without_error(reply: CommandLine.arguments[3])
        case "chat_error":
            chat_error(message: CommandLine.arguments[3])
        case "startup_error":
            startup_error()
        default:
            fail("Unknown scenario: \(scenario)")
        }
    }
}

func windows() -> [AXUIElement] {
    attribute(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
}
func wait_for(_ description: String, matching: (AXUIElement) -> Bool) -> AXUIElement {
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
    let item = wait_for(title) { labels($0).contains(title) && role($0) == "AXButton" }
    check(AXUIElementPerformAction(item, kAXPressAction as CFString), "press \(title)")
}

func row(_ title: String) {
    let item = wait_for(title) { role($0) == "AXRow" && elements($0).contains { labels($0).contains(title) } }
    check(AXUIElementSetAttributeValue(item, kAXSelectedAttribute as CFString, kCFBooleanTrue), "select \(title)")
}

func window_count(_ title: String, _ count: Int) {
    _ = wait_for("\(count) windows titled \(title)") { _ in windows().filter { labels($0).contains(title) }.count == count }
}

func visible(_ title: String) {
    _ = wait_for(title) { labels($0).contains(title) }
}

func banner(_ text: String) {
    let element = wait_for(text) { labels($0).contains(text) }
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
