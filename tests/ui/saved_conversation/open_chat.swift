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
let field = wait_for("Secret key") { element in
    role(element) == "AXTextField" && labels(element).contains("Secret key")
}
check(AXUIElementSetAttributeValue(field, kAXFocusedAttribute as CFString, kCFBooleanTrue), "focus secret key")
check(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, secret as CFString), "enter secret key")
check(AXUIElementPerformAction(field, kAXConfirmAction as CFString), "confirm secret key")
press("Link device")
_ = wait_for("Empty chat selected") { element in
    is_row(element, titled: "Empty chat") && attribute(element, kAXSelectedAttribute) as? Bool == true
}
let row = wait_for("Picnic plans in the conversation list") { is_row($0, titled: "Picnic plans") }
check(AXUIElementSetAttributeValue(row, kAXSelectedAttribute as CFString, kCFBooleanTrue), "select Picnic plans")
_ = wait_for("Picnic plans selected") { element in
    is_row(element, titled: "Picnic plans") && attribute(element, kAXSelectedAttribute) as? Bool == true
}
let expected_reply = "Pack the blue blanket and two cups."
_ = wait_for(expected_reply) { labels($0).contains(expected_reply) }
print("Opened Picnic plans and read the saved reply.")

func is_row(_ element: AXUIElement, titled title: String) -> Bool {
    role(element) == "AXRow" && elements(element).contains { labels($0).contains(title) }
}

func press(_ title: String) {
    let button = wait_for("enabled button " + title) { role($0) == "AXButton" && labels($0).contains(title) && attribute($0, kAXEnabledAttribute) as? Bool == true }
    check(AXUIElementPerformAction(button, kAXPressAction as CFString), "press \(title)")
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
