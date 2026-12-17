import ApplicationServices
import Foundation

// XCTest can inspect the window frame but cannot set it.
let app = AXUIElementCreateApplication(pid_t(CommandLine.arguments[1])!)
let deadline = Date().addingTimeInterval(15)
var origin = CGPoint(x: 36, y: 48)
var size = CGSize(width: 1000, height: 740)
let position = AXValueCreate(.cgPoint, &origin)!
let dimensions = AXValueCreate(.cgSize, &size)!

repeat {
    var value: CFTypeRef?
    AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &value)

    if let window = (value as? [AXUIElement])?.first {
        // Move first so macOS has room to resize the window.
        if AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, position) == .success,
           AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, dimensions) == .success,
           AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue) == .success {
            // vm.sh can now start installing the iPhone apps.
            try Data().write(to: URL(filePath: "mac-window-ready"))
            exit(0)
        }
    }

    Thread.sleep(forTimeInterval: 0.1)
} while Date() < deadline

fatalError("Could not position Agent. Check Accessibility in the gallery VM.")
