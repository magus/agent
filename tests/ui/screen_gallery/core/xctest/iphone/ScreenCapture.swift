import XCTest
import Vision

@MainActor
class ScreenCapture: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")

    override func setUpWithError() throws {
        continueAfterFailure = false
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
    }

    func start_with_welcome() {
        app.launchEnvironment["AGENT_TEST_WELCOME_RENDERER"] = "metal"
        app.launch()
    }

    func start_after_welcome() {
        // Use the static Welcome icon when the test starts on the next screen.
        app.launchEnvironment["AGENT_TEST_WELCOME_RENDERER"] = "static"
        app.launch()
    }

    // XCTest can find a toast while it is still sliding into place.
    func toast_center_y(_ toast: XCUIElement) -> CGFloat {
        let deadline = ContinuousClock.now + .seconds(2)
        var frame = toast.frame
        repeat {
            Thread.sleep(forTimeInterval: 0.05)
            let next = toast.frame
            if !next.isEmpty && next == frame { return next.midY }
            frame = next
        } while ContinuousClock.now < deadline

        XCTFail("The toast did not settle")
        return frame.midY
    }

    func save(
        _ screen: String,
        _ state: String,
        stable_for: TimeInterval = 0.25
    ) throws {
        let start = ContinuousClock.now
        defer { print("Capture \(screen)/\(state): \(start.duration(to: .now))") }

        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let group = docs.appendingPathComponent("gallery/" + screen + "/" + state)
        try FileManager.default.createDirectory(at: group, withIntermediateDirectories: true)
        let path = group.appendingPathComponent("iphone.png")

        // A sheet can enter the accessibility tree while it is still sliding into place.
        var screenshot = XCUIScreen.main.screenshot()
        var png = screenshot.pngRepresentation
        var unchanged_since = ProcessInfo.processInfo.systemUptime
        let deadline = unchanged_since + 15

        while ProcessInfo.processInfo.systemUptime < deadline {
            // The banner check applies to both frames if they match byte for byte.
            let next_frame = ProcessInfo.processInfo.systemUptime + 0.25
            let display = try XCTUnwrap(screenshot.image.cgImage)
            let banner = try has_setup_notification(display)
            let remaining = next_frame - ProcessInfo.processInfo.systemUptime
            if remaining > 0 {
                Thread.sleep(forTimeInterval: remaining)
            }

            let next = XCUIScreen.main.screenshot()
            let next_png = next.pngRepresentation

            let sampled_at = ProcessInfo.processInfo.systemUptime
            if banner || next_png != png {
                unchanged_since = sampled_at
            } else if sampled_at - unchanged_since >= stable_for {
                XCTAssertEqual(display.width, 1170, "Expected the full iPhone 17e display")
                XCTAssertEqual(display.height, 2532, "Expected the full iPhone 17e display")
                try next_png.write(to: path)
                return
            }

            screenshot = next
            png = next_png
        }

        XCTFail("The screen kept changing or showed a system notification: " + screen + "/" + state)
        throw CocoaError(.fileWriteUnknown)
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

extension ScreenCapture {
    func save_key(_ screen: String, _ state: String, key: XCUIElement) throws {
        try save(screen, state)

        let frame = key.frame
        let scale = UIScreen.main.scale
        let bounds = [frame.minX, frame.minY, frame.width, frame.height].map { $0 * scale }
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let file = docs.appendingPathComponent("gallery/" + screen + "/" + state + "/iphone.key.json")
        try JSONEncoder().encode(bounds).write(to: file)
    }
}
