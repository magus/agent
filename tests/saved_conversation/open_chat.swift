import AppKit
import ApplicationServices

// Address one PID throughout. A developer's running Agent may have the same bundle ID.
let pid = pid_t(CommandLine.arguments[1])!
let app = AXUIElementCreateApplication(pid)
let secret = CommandLine.arguments[2]
guard AXIsProcessTrusted() else {
    fail("Allow Accessibility for the terminal running Cargo in System Settings > Privacy & Security.")
}
AXUIElementSetMessagingTimeout(app, 2)
AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
press("Link workspace")
press("Use a secret key")
let field = waitFor("Secret key") { element in
    role(element) == "AXTextField" && labels(element).contains("Secret key")
}
check(AXUIElementSetAttributeValue(field, kAXFocusedAttribute as CFString, kCFBooleanTrue), "focus secret key")
check(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, secret as CFString), "enter secret key")
check(AXUIElementPerformAction(field, kAXConfirmAction as CFString), "confirm secret key")
press("Link device")
_ = waitFor("Empty chat selected") { element in
    isRow(element, titled: "Empty chat") && attribute(element, kAXSelectedAttribute) as? Bool == true
}
let row = waitFor("Picnic plans in the conversation list") { isRow($0, titled: "Picnic plans") }
check(AXUIElementSetAttributeValue(row, kAXSelectedAttribute as CFString, kCFBooleanTrue), "select Picnic plans")
_ = waitFor("Picnic plans selected") { element in
    isRow(element, titled: "Picnic plans") && attribute(element, kAXSelectedAttribute) as? Bool == true
}
let expectedReply = "Pack the blue blanket and two cups."
_ = waitFor(expectedReply) { labels($0).contains(expectedReply) }
print("Opened Picnic plans and read the saved reply.")

func isRow(_ element: AXUIElement, titled title: String) -> Bool {
    role(element) == "AXRow" && elements(element).contains { labels($0).contains(title) }
}

func press(_ title: String) {
    let button = waitFor("enabled button " + title) { role($0) == "AXButton" && labels($0).contains(title) && attribute($0, kAXEnabledAttribute) as? Bool == true }
    check(AXUIElementPerformAction(button, kAXPressAction as CFString), "press \(title)")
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
    [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute].compactMap {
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
