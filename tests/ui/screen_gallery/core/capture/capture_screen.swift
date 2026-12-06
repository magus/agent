import AppKit
import ApplicationServices

@MainActor
func capture_screen() async throws {
    let gallery_size = CGSize(width: 1000, height: 740)
    let window = try await size_gallery_window(to: gallery_size)
    check(AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue), "activate Agent")
    // Let WindowServer draw the resized, active window before taking the screenshot.
    try await Task.sleep(for: .milliseconds(1500))
    guard attribute(app, kAXFrontmostAttribute) as? Bool == true,
          let focused_window = attribute(app, kAXFocusedWindowAttribute),
          CFEqual(focused_window, window) else {
        fail("Agent must be frontmost with its window focused for the capture")
    }
    guard let window_frame = frame(window), window_frame.size == gallery_size else {
        fail("Expected a full 1000 × 740 pt gallery window")
    }
    let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
    guard let target = info.first(where: { item in
        guard item[kCGWindowOwnerPID as String] as? Int32 == pid,
              item[kCGWindowLayer as String] as? Int == 0,
              let bounds = item[kCGWindowBounds as String] as? [String: CGFloat],
              let rect = CGRect(dictionaryRepresentation: bounds as CFDictionary) else { return false }
        return rect == window_frame
    }), let id = target[kCGWindowNumber as String] as? Int else { fail("Missing full gallery window at \(window_frame)") }
    let path = URL(fileURLWithPath: CommandLine.arguments[3])
    let capture = Process()
    capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    capture.arguments = ["-x", "-o", "-l", String(id), path.path]
    try capture.run()
    capture.waitUntilExit()
    guard capture.terminationStatus == 0 else {
        let permission = CGPreflightScreenCaptureAccess()
        fail("screencapture exited \(capture.terminationStatus) for window \(id). CGPreflightScreenCaptureAccess() = \(permission)")
    }
    guard let bitmap = NSBitmapImageRep(data: try Data(contentsOf: path)),
          bitmap.pixelsWide == Int(gallery_size.width) * 2,
          bitmap.pixelsHigh == Int(gallery_size.height) * 2 else {
        fail("Expected the full window at 2× (2000 × 1480 pixels)")
    }
}

@MainActor
private func size_gallery_window(to size: CGSize) async throws -> AXUIElement {
    let list = windows()
    let main = list.first { attribute($0, kAXMainAttribute) as? Bool == true }
    guard let window = main ?? list.first else { fail("Missing Agent window") }
    if frame(window)?.size == size { return window }

    var requested_size = size
    let value = AXValueCreate(.cgSize, &requested_size)!
    check(AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, value), "resize gallery window")
    let deadline = Date().addingTimeInterval(5)
    while frame(window)?.size != size {
        if Date() >= deadline { fail("Window did not resize to \(size), got \(String(describing: frame(window)))") }
        try await Task.sleep(for: .milliseconds(50))
    }
    return window
}
