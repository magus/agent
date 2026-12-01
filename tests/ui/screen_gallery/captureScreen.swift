import AppKit
import ApplicationServices
import Vision

@MainActor
func captureScreen() async throws {
    visible(CommandLine.arguments[4])
    let window = windows().first!
    var size = CGSize(width: 1000, height: 740)
    check(AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString,
                                       AXValueCreate(.cgSize, &size)!), "size gallery window")
    let steps = Array(CommandLine.arguments.dropFirst(5))
    var expectedImageText: String?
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
            let triangle = waitFor(title) { role($0) == "AXDisclosureTriangle" && labels($0).contains(title) }
            try await Task.sleep(for: .milliseconds(700))
            guard let bounds = frame(triangle) else { fail("Missing disclosure bounds") }
            let sheet = windows().flatMap(elements).first { role($0) == "AXSheet" }!
            let sheetFrame = frame(sheet)!
            let point = CGPoint(x: sheetFrame.minX + 34, y: bounds.midY)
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
            let item = waitFor(title) { labels($0).contains(title) && role($0) != "AXStaticText" }
            check(AXUIElementPerformAction(item, kAXPressAction as CFString), "press " + title)
        case "scroll right":
            let bar = waitFor("horizontal JSON scrollbar") {
                role($0) == "AXScrollBar" && attribute($0, kAXOrientationAttribute) as? String == "AXHorizontalOrientation"
            }
            check(AXUIElementSetAttributeValue(bar, kAXValueAttribute as CFString, 1 as CFNumber),
                  "scroll JSON to the end")
            expectedImageText = title
        case "search":
            menu("Find…")
            let field = waitFor("focused search") { role($0) == "AXTextField" && labels($0).contains("Search titles") }
            check(AXUIElementSetAttributeValue(field, kAXValueAttribute as CFString, title as CFString), "set search")
        case "contains":
            _ = waitFor(title) { labels($0).contains(where: { $0.contains(title) }) }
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
            expectedImageText = title
        default: fail("Unknown gallery step: " + steps[index])
        }
    }
    // Let transient scroll bars fade after opening or expanding content.
    try await Task.sleep(for: .milliseconds(1500))
    let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
    guard let target = info.first(where: {
        $0[kCGWindowOwnerPID as String] as? Int32 == pid && $0[kCGWindowLayer as String] as? Int == 0
    }), let id = target[kCGWindowNumber as String] as? Int else { fail("Missing gallery window") }
    let capture = Process()
    capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
    capture.arguments = ["-x", "-o", "-l", String(id), CommandLine.arguments[3]]
    try capture.run()
    capture.waitUntilExit()
    guard capture.terminationStatus == 0 else { fail("Window capture failed") }
    let path = URL(fileURLWithPath: CommandLine.arguments[3])
    let redactKey = path.lastPathComponent == "save_key.png"
    if let sheet = windows().flatMap(elements).first(where: { role($0) == "AXSheet" }),
       let sheetFrame = frame(sheet),
       let windowFrame = frame(window),
       windowFrame.contains(sheetFrame) {
        let bitmap = NSBitmapImageRep(data: try Data(contentsOf: path))!
        let scale = CGFloat(bitmap.pixelsWide) / windowFrame.width
        let region = sheetFrame.offsetBy(dx: -windowFrame.minX, dy: -windowFrame.minY)
            .applying(CGAffineTransform(scaleX: scale, y: scale))
        let cropped = bitmap.cgImage!.cropping(to: region.integral)!
        var result = cropped
        if redactKey {
            let key = waitFor("generated secret key") { labels($0).contains(where: { $0.range(of: "^[0-9A-F-]{72}$", options: .regularExpression) != nil }) }
            guard let bounds = frame(key) else { fail("Missing secret key bounds") }
            let redaction = CGRect(x: (bounds.minX - sheetFrame.minX) * scale,
                                   y: (sheetFrame.maxY - bounds.maxY) * scale,
                                   width: (sheetFrame.width - 2 * (bounds.minX - sheetFrame.minX)) * scale,
                                   height: bounds.height * scale)
            let context = CGContext(data: nil, width: cropped.width, height: cropped.height,
                                    bitsPerComponent: 8, bytesPerRow: cropped.width * 4,
                                    space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
            context.draw(cropped, in: CGRect(x: 0, y: 0, width: cropped.width, height: cropped.height))
            context.setFillColor(CGColor(gray: 0.4, alpha: 1))
            context.fill(redaction.integral)
            result = context.makeImage()!
        }
        try NSBitmapImageRep(cgImage: result).representation(using: .png, properties: [:])!.write(to: path)
    } else if redactKey {
        fail("Could not locate the sheet containing the secret key")
    }

    if let expectedImageText {
        let request = VNRecognizeTextRequest()
        request.recognitionLanguages = ["en-US"]
        let handler = VNImageRequestHandler(url: path)
        try handler.perform([request])

        // A confirmation title can wrap across lines in the saved image.
        let lines = request.results?.compactMap { $0.topCandidates(1).first?.string } ?? []
        guard lines.joined(separator: " ").contains(expectedImageText) else {
            fail("Captured screenshot is missing text: " + expectedImageText)
        }
    }
}
