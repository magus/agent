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
        case "inspect":
            assert_splash()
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
            assert_splash()
            try await capture_screen()
        default:
            fail("Unknown shell check")
        }
        guard NSRunningApplication(processIdentifier: pid)?.terminate() == true else {
            fail("Could not quit Agent")
        }
    }
}

func assert_splash() {
    guard windows().count == 1, let window = windows().first else { fail("Expected one window") }
    guard attribute(window, kAXTitleAttribute) as? String == "Agent" else { fail("Unexpected window title") }
    let chrome = ["AXCloseButton", "AXMinimizeButton", "AXZoomButton", "AXFullScreenButton"]
    for element in elements(window) {
        switch role(element) {
        case "AXWindow", "AXGroup": continue
        case "AXButton" where chrome.contains(attribute(element, kAXSubroleAttribute) as? String ?? ""): continue
        case "AXStaticText" where labels(element).contains("Agent"): continue
        default: fail("Unexpected shell element: " + String(describing: role(element)) + " " + labels(element).joined(separator: ", "))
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
