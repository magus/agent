import AppKit
import ApplicationServices
import Vision

@MainActor
func capture_screen() async throws {
    visible(CommandLine.arguments[4])
    let gallery_size = CGSize(width: 1000, height: 740)
    _ = try await size_gallery_window(to: gallery_size)
    let steps = Array(CommandLine.arguments.dropFirst(5))
    var expected_image_text: String?
    for index in stride(from: 0, to: steps.count, by: 2) {
        let title = steps[index + 1]
        switch steps[index] {
        case "invite":
            let target = NSAppleEventDescriptor(processIdentifier: pid)
            let event = NSAppleEventDescriptor(eventClass: AEEventClass(kInternetEventClass),
                                               eventID: AEEventID(kAEGetURL), targetDescriptor: target,
                                               returnID: AEReturnID(kAutoGenerateReturnID), transactionID: AETransactionID(kAnyTransactionID))
            event.setParam(NSAppleEventDescriptor(string: "agent-workspace://link/" + title),
                           forKeyword: AEKeyword(keyDirectObject))
            _ = try event.sendEvent(options: [.noReply], timeout: 5)
        case "select": row(title)
        case "disclose":
            let triangle = wait_for(title) { role($0) == "AXDisclosureTriangle" && labels($0).contains(title) }
            try await Task.sleep(for: .milliseconds(700))
            guard let bounds = frame(triangle) else { fail("Missing disclosure bounds") }
            let sheet = windows().flatMap(elements).first { role($0) == "AXSheet" }!
            let sheet_frame = frame(sheet)!
            let point = CGPoint(x: sheet_frame.minX + 34, y: bounds.midY)
            let system = AXUIElementCreateSystemWide()
            var hit: AXUIElement?
            var owner: pid_t = 0
            _ = NSRunningApplication(processIdentifier: pid)?.activate()
            try await Task.sleep(for: .milliseconds(350))
            check(AXUIElementCopyElementAtPosition(system, Float(point.x), Float(point.y), &hit), "locate disclosure")
            guard let hit, AXUIElementGetPid(hit, &owner) == .success, owner == pid else { fail("Another app covers the pairing sheet") }
            guard role(hit) == "AXDisclosureTriangle", labels(hit).contains(title) else { fail("Disclosure moved before click") }
            for type in [CGEventType.leftMouseDown, .leftMouseUp] {
                let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point, mouseButton: .left)!
                event.setIntegerValueField(.mouseEventClickState, value: 1)
                event.post(tap: .cghidEventTap)
                try await Task.sleep(for: .milliseconds(60))
            }
            try await Task.sleep(for: .milliseconds(300))

        case "click":
            let item = wait_for(title) { labels($0).contains(title) && role($0) != "AXStaticText" }
            check(AXUIElementPerformAction(item, kAXPressAction as CFString), "press " + title)
        case "scroll right":
            _ = try await size_gallery_window(to: gallery_size)
            let bar = wait_for("horizontal JSON scrollbar") {
                role($0) == "AXScrollBar" && attribute($0, kAXOrientationAttribute) as? String == "AXHorizontalOrientation"
            }
            check(AXUIElementSetAttributeValue(bar, kAXValueAttribute as CFString, 1 as CFNumber),
                  "scroll JSON to the end")
            expected_image_text = title
        case "compose":
            let editor = wait_for("Message Agent") { role($0) == "AXTextArea" && labels($0).contains("Message Agent") }
            check(AXUIElementSetAttributeValue(editor, kAXValueAttribute as CFString, title as CFString), "enter draft")
            _ = wait_for("enabled Send button") {
                role($0) == "AXButton" && labels($0).contains("Send") && attribute($0, kAXEnabledAttribute) as? Bool == true
            }
            expected_image_text = title
        case "search":
            menu("Find…")
            let field = wait_for("focused search") { role($0) == "AXTextField" && labels($0).contains("Search titles") }
            check(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, title as CFString), "set search")
        case "contains":
            _ = wait_for(title) { labels($0).contains(where: { $0.contains(title) }) }
        case "absent":
            let deadline = Date().addingTimeInterval(10)
            while windows().flatMap(elements).contains(where: { labels($0).contains(title) }) {
                if Date() >= deadline { fail(title + " remained visible") }
                try await Task.sleep(for: .milliseconds(50))
            }
        case "menu": menu(title)
        case "press": press(title)
        case "visible": visible(title)
        case "confirmation":
            visible(title)
            expected_image_text = title
        default: fail("Unknown gallery step: " + steps[index])
        }
    }
    let window = try await size_gallery_window(to: gallery_size)
    // Wait for the window to finish resizing and for transient scroll bars to fade.
    try await Task.sleep(for: .milliseconds(1500))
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
    let capture = Process()
    capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    capture.arguments = ["-x", "-o", "-l", String(id), CommandLine.arguments[3]]
    try capture.run()
    capture.waitUntilExit()
    guard capture.terminationStatus == 0 else { fail("Window capture failed") }
    let path = URL(fileURLWithPath: CommandLine.arguments[3])
    guard let bitmap = NSBitmapImageRep(data: try Data(contentsOf: path)),
          bitmap.pixelsWide == Int(gallery_size.width) * 2,
          bitmap.pixelsHigh == Int(gallery_size.height) * 2 else {
        fail("Expected the full window at 2× (2000 × 1480 pixels)")
    }
    if path.lastPathComponent == "save_key.png" {
        let key = wait_for("generated secret key") {
            labels($0).contains(where: { $0.range(of: "^[0-9A-F-]{72}$", options: .regularExpression) != nil })
        }
        guard let sheet = elements(window).first(where: { role($0) == "AXSheet" }),
              let sheet_frame = frame(sheet), let bounds = frame(key),
              sheet_frame.contains(bounds), window_frame.contains(sheet_frame) else {
            fail("Could not locate the secret key in the captured window")
        }

        // Cover the full key row. Keep every other part of the window visible.
        let scale = CGFloat(bitmap.pixelsWide) / window_frame.width
        let row = CGRect(x: (bounds.minX - window_frame.minX) * scale,
                         y: (window_frame.maxY - bounds.maxY) * scale,
                         width: (sheet_frame.width - 2 * (bounds.minX - sheet_frame.minX)) * scale,
                         height: bounds.height * scale)
        let context = CGContext(data: nil, width: bitmap.pixelsWide, height: bitmap.pixelsHigh,
                                bitsPerComponent: 8, bytesPerRow: bitmap.pixelsWide * 4,
                                space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        context.draw(bitmap.cgImage!, in: CGRect(x: 0, y: 0, width: bitmap.pixelsWide, height: bitmap.pixelsHigh))
        context.setFillColor(CGColor(gray: 0.4, alpha: 1))
        context.fill(row.integral)
        let result = NSBitmapImageRep(cgImage: context.makeImage()!)
        try result.representation(using: .png, properties: [:])!.write(to: path)
    }

    if let expected_image_text {
        let request = VNRecognizeTextRequest()
        request.recognitionLanguages = ["en-US"]
        let handler = VNImageRequestHandler(url: path)
        try handler.perform([request])

        // A confirmation title can wrap across lines in the saved image.
        let lines = request.results?.compactMap { $0.topCandidates(1).first?.string } ?? []
        guard lines.joined(separator: " ").contains(expected_image_text) else {
            fail("Captured screenshot is missing text: " + expected_image_text)
        }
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
