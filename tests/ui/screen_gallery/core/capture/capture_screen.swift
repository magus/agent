import AppKit
import ApplicationServices

@MainActor
func capture_screen(to path: URL) async throws {
    let gallery_size = CGSize(width: 1000, height: 740)
    let window = try await size_gallery_window(to: gallery_size)
    check(AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue), "activate Agent")

    // Sheets and toasts can enter the accessibility tree before they finish drawing.
    let deadline = ContinuousClock.now + .seconds(5)
    var previous: Data?
    repeat {
        try await Task.sleep(for: .milliseconds(200))
        let pixels = try capture_frame(window: window, size: gallery_size, path: path)
        if pixels == previous { return }
        previous = pixels
    } while ContinuousClock.now < deadline
    fail("Gallery window did not settle at " + path.path)
}

@MainActor
private func capture_frame(window: AXUIElement, size: CGSize, path: URL) throws -> Data {
    guard attribute(app, kAXFrontmostAttribute) as? Bool == true,
          let focused_window = attribute(app, kAXFocusedWindowAttribute) else {
        fail("Agent must be frontmost with its window focused for the capture")
    }
    guard let window_frame = frame(window), window_frame.size == size else {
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
    let capture = Process()
    capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    let has_overlay = info.contains { item in
        guard item[kCGWindowOwnerPID as String] as? Int32 == pid,
              let layer = item[kCGWindowLayer as String] as? Int, layer > 0,
              let bounds = item[kCGWindowBounds as String] as? [String: CGFloat] else { return false }
        return CGRect(dictionaryRepresentation: bounds as CFDictionary) == window_frame
    }
    if CFEqual(focused_window, window) && !has_overlay {
        capture.arguments = ["-x", "-o", "-l", String(id), path.path]
    } else {
        guard CFEqual(focused_window, window) || role(focused_window as! AXUIElement) == "AXSheet" || elements(window).contains(where: { role($0) == "AXSheet" }) else {
            fail("Expected the capture window or its sheet to have focus")
        }
        let rect = [window_frame.origin.x, window_frame.origin.y, window_frame.width, window_frame.height]
        let region = rect.map { String(Int($0)) }.joined(separator: ",")
        capture.arguments = ["-x", "-R", region, path.path]
    }
    try capture.run()
    capture.waitUntilExit()
    guard capture.terminationStatus == 0 else {
        let permission = CGPreflightScreenCaptureAccess()
        fail("screencapture exited \(capture.terminationStatus) for window \(id). CGPreflightScreenCaptureAccess() = \(permission)")
    }
    guard let bitmap = NSBitmapImageRep(data: try Data(contentsOf: path)),
          bitmap.pixelsWide == Int(size.width) * 2,
          bitmap.pixelsHigh == Int(size.height) * 2 else {
        fail("Expected the full window at 2× (2000 × 1480 pixels)")
    }
    guard let pixels = bitmap.cgImage?.dataProvider?.data else { fail("Missing captured pixels") }
    return pixels as Data
}

@MainActor
private func size_gallery_window(to size: CGSize) async throws -> AXUIElement {
    let list = windows()
    let main = list.first { attribute($0, kAXMainAttribute) as? Bool == true }
    guard let window = main ?? list.first else { fail("Missing Agent window") }
    if frame(window)?.size == size { return window }

    // macOS constrains the new size to the space beside the current window origin.
    var origin = CGPoint(x: 36, y: 48)
    let position = AXValueCreate(.cgPoint, &origin)!
    check(AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, position), "position gallery window")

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
