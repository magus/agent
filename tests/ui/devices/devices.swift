import AppKit
import ApplicationServices

@MainActor
extension UIDriver {
    static func rename_peer() {
        visible("Example chat")
        menu("Devices…")
        press("Rename Office Mac")
        let field = wait_for("Device name") { role($0) == "AXTextField" && labels($0).contains("Device name") }
        check(AXUIElementSetAttributeValue(field, kAXFocusedAttribute as CFString, kCFBooleanTrue), "focus device name")
        check(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, "Studio" as CFString), "rename device")
        check(AXUIElementPerformAction(field, kAXConfirmAction as CFString), "confirm device name")
        press("Rename Studio")
        press("Use reported name: Office Mac")
        visible("Rename Office Mac")
    }
}
