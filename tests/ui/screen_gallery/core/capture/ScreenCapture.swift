import XCTest
import Vision

@MainActor
class ScreenCapture: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")

    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    func launch_fixture(_ name: String) throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_GALLERY_ENDPOINT"])
        let home = URL(fileURLWithPath: endpoint).deletingLastPathComponent()
        let selection_path = "Library/Application Support/Agent/client/selection.json"
        let selection = home.appendingPathComponent(selection_path)
        let fixture = home.appendingPathComponent(name)

        app.terminate()
        switch name {
        case "fresh":
            if FileManager.default.fileExists(atPath: selection.path) {
                try FileManager.default.removeItem(at: selection)
            }
        case "startup":
            try Data("invalid selection".utf8).write(to: selection, options: .atomic)
        default:
            let saved = try Data(contentsOf: fixture.appendingPathComponent(selection_path))
            try saved.write(to: selection, options: .atomic)
        }
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = name == "startup"
            ? endpoint : fixture.appendingPathComponent("service.json").path
        app.launch()
    }

    func save(_ screen: String, _ state: String, showing title: String) throws {
        let visible = app.descendants(matching: .any).matching(NSPredicate(format: "label == %@ OR value == %@", title, title)).firstMatch
        XCTAssertTrue(visible.exists || visible.waitForExistence(timeout: 10), "Missing " + title + "\n" + app.debugDescription)
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let group = docs.appendingPathComponent("gallery/" + screen)
        try FileManager.default.createDirectory(at: group, withIntermediateDirectories: true)
        let path = group.appendingPathComponent(state + ".png")
        // A sheet can enter the accessibility tree while it is still sliding into place.
        var screenshot = XCUIScreen.main.screenshot()
        var png = screenshot.pngRepresentation
        var settled = false
        let deadline = Date().addingTimeInterval(15)
        while Date() < deadline {
            Thread.sleep(forTimeInterval: 0.25)
            let next = XCUIScreen.main.screenshot()
            let next_png = next.pngRepresentation
            settled = next_png == png
            screenshot = next
            png = next_png
            if settled {
                let frame = try XCTUnwrap(next.image.cgImage)
                if try !has_setup_notification(frame) { break }
                settled = false
            }
        }
        XCTAssertTrue(settled, "The screen kept changing or showed a system notification: " + screen + "/" + state)
        let display = try XCTUnwrap(screenshot.image.cgImage)
        XCTAssertEqual(display.width, 1170, "Expected the full iPhone 17e display")
        XCTAssertEqual(display.height, 2532, "Expected the full iPhone 17e display")
        if state == "save_secret_key" {
            let key = app.staticTexts.matching(NSPredicate(format: "label MATCHES %@", "[0-9A-F-]{72}")).firstMatch
            XCTAssertTrue(key.exists)
            let key_frame = key.frame
            let line_height = UIFont.preferredFont(forTextStyle: .body).lineHeight
            let line_count = Int((key_frame.height / line_height).rounded())
            XCTAssertTrue([3, 4].contains(line_count), "Unexpected secret key line count: " + String(line_count))
            if line_count == 4 {
                try Data().write(to: path.appendingPathExtension("four_lines"))
            }
            let image = screenshot.image
            let format = UIGraphicsImageRendererFormat()
            format.scale = image.scale
            let redacted = UIGraphicsImageRenderer(size: image.size, format: format).pngData { context in
                image.draw(at: .zero)
                context.cgContext.setFillColor(UIColor.gray.cgColor)
                var row = key_frame
                row.size.width = app.frame.width - 2 * row.minX
                context.cgContext.fill(row.integral)
            }
            try redacted.write(to: path)
        } else {
            try png.write(to: path)
        }
    }

    // A new simulator can show this SpringBoard banner after the app is already idle.
    private func has_setup_notification(_ image: CGImage) throws -> Bool {
        let request = VNRecognizeTextRequest()
        request.regionOfInterest = CGRect(x: 0, y: 0.84, width: 1, height: 0.16)
        request.recognitionLevel = .fast
        request.usesLanguageCorrection = false
        let handler = VNImageRequestHandler(cgImage: image)
        try handler.perform([request])
        return request.results?.contains { observation in
            observation.topCandidates(1).first?.string.contains("Ready for Apple Intelligence") == true
        } == true
    }
}
@MainActor
class SavedChatScreens: ScreenCapture {
    override func setUpWithError() throws {
        continueAfterFailure = false
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_GALLERY_ENDPOINT"])
        // Each method starts in the fixture's saved chat, including methods run on their own.
        app.terminate()
        let home = URL(fileURLWithPath: endpoint).deletingLastPathComponent()
        let selection = home.appendingPathComponent("Library/Application Support/Agent/client/selection.json")
        let original = try Data(contentsOf: home.appendingPathComponent("gallery-selection.json"))
        try original.write(to: selection, options: .atomic)
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()
        let message = app.staticTexts["Where are the notes?"].firstMatch
        let row = app.buttons["Example chat"].firstMatch
        if message.exists { return }
        let ready = XCTNSPredicateExpectation(predicate: NSPredicate { _, _ in
            message.exists || (row.exists && row.isHittable)
        }, object: nil)
        let result = XCTWaiter.wait(for: [ready], timeout: 15)
        if result != .completed {
            let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
            attachment.name = "Saved chat did not open"
            add(attachment)
            XCTFail("Expected the saved message or its chat list row.\n" + app.debugDescription)
            return
        }
        if !message.exists {
            row.tap()
            XCTAssertTrue(message.waitForExistence(timeout: 10))
        }
    }

    func settings(_ item: String) {
        let button = app.buttons["Settings"].firstMatch
        XCTAssertTrue(button.exists || button.waitForExistence(timeout: 15))
        button.tap()
        app.buttons[item].tap()
    }
}
