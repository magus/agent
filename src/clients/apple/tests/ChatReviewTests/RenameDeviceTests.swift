#if os(macOS)
import AppKit
import ApplicationServices

@MainActor
enum RenameDeviceTests {
    static func check() async {
        NSApp.setActivationPolicy(.regular)
        NSApp.activate(ignoringOtherApps: true)
        let app = AXUIElementCreateApplication(getpid())
        AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
        let rename = await control("Rename Office Mac", app: app)
        AXUIElementPerformAction(rename, kAXPressAction as CFString)
        let field = await control("Device name", app: app)
        AXUIElementSetAttributeValue(field, kAXFocusedAttribute as CFString, kCFBooleanTrue)
        await Task.yield()
        guard let editor = NSApp.keyWindow?.firstResponder as? NSTextView else {
            print("Device name field did not receive focus")
            exit(1)
        }
        editor.selectAll(nil)
        editor.insertText("Studio", replacementRange: editor.selectedRange())
        await Task.yield()
        let save = await control("Save name for Office Mac", app: app)
        AXUIElementPerformAction(save, kAXPressAction as CFString)

        let renamed = await control("Rename Studio", app: app)
        AXUIElementPerformAction(renamed, kAXPressAction as CFString)
        let reset = await control("Use reported name: Office Mac", app: app)
        AXUIElementPerformAction(reset, kAXPressAction as CFString)
        _ = await control("Rename Office Mac", app: app)
        print("Renamed the registered device and restored its reported name")
        exit(0)
    }

    private static func control(_ name: String, app: AXUIElement) async -> AXUIElement {
        let deadline = ContinuousClock.now + .seconds(5)
        while ContinuousClock.now < deadline {
            var stack = attribute(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
            while let element = stack.popLast() {
                for key in [kAXTitleAttribute, kAXDescriptionAttribute, kAXPlaceholderValueAttribute] {
                    guard let text = attribute(element, key) as? String else { continue }
                    if text == name { return element }
                }
                stack += attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
            }
            try? await Task.sleep(for: .milliseconds(50))
        }
        print("Missing control: \(name)")
        exit(1)
    }

    private static func attribute(_ element: AXUIElement, _ key: String) -> CFTypeRef? {
        var value: CFTypeRef?
        AXUIElementCopyAttributeValue(element, key as CFString, &value)
        return value
    }
}
#endif
