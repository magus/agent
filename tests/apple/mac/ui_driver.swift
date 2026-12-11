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

        _ = wait_for("Agent window") { role($0) == "AXWindow" }
        switch CommandLine.arguments[2] {
        case "welcome":
            let directory = URL(fileURLWithPath: CommandLine.arguments[3])
            _ = wait_for("Service unavailable") { labels($0).contains("Service unavailable") }
            let retry = wait_for("Retry") { role($0) == "AXButton" && labels($0).contains("Retry") }
            try await capture_screen(to: directory.appendingPathComponent("startup_error/macos.png"))

            check(AXUIElementPerformAction(retry, kAXPressAction as CFString), "retry startup")
            assert_welcome()
            try await capture_screen(to: directory.appendingPathComponent("initial/macos.png"))
        case "save-key":
            try await check_save_key(in: URL(fileURLWithPath: CommandLine.arguments[3]))
        case "join-workspace":
            try await check_join_workspace(in: URL(fileURLWithPath: CommandLine.arguments[3]))
        case "tool", "member":
            let expects_tool_badge = CommandLine.arguments[2] == "tool"
            let screenshot = URL(fileURLWithPath: CommandLine.arguments[3])

            try await check_workspace_member(expects_tool_badge: expects_tool_badge, screenshot: screenshot)
        case "legacy-link":
            let event = NSAppleEventDescriptor(
                eventClass: AEEventClass(kInternetEventClass),
                eventID: AEEventID(kAEGetURL),
                targetDescriptor: NSAppleEventDescriptor(processIdentifier: pid),
                returnID: AEReturnID(kAutoGenerateReturnID),
                transactionID: AETransactionID(kAnyTransactionID)
            )
            event.setParam(NSAppleEventDescriptor(string: "agent-workspace://link/old"), forKeyword: AEKeyword(keyDirectObject))
            _ = try event.sendEvent(options: [.noReply], timeout: 5)
            try await Task.sleep(for: .milliseconds(500))
            assert_welcome()
        default:
            fail("Unknown Welcome check")
        }
        guard NSRunningApplication(processIdentifier: pid)?.terminate() == true else {
            fail("Could not quit Agent")
        }
    }
}

func assert_welcome() {
    guard windows().count == 1, let window = windows().first else { fail("Expected one window") }
    guard attribute(window, kAXTitleAttribute) as? String == "Agent" else { fail("Unexpected window title") }
    for name in ["Create workspace", "Join workspace"] {
        let button = wait_for(name) { role($0) == "AXButton" && labels($0).contains(name) }
        guard attribute(button, kAXEnabledAttribute) as? Bool == true else { fail("\(name) is disabled") }
    }
    guard !elements(window).contains(where: { labels($0).contains("Retry") }) else {
        fail("Retry remained visible after the service recovered")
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
