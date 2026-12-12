import XCTest
import Vision

@MainActor
class ScreenCapture: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")

    override func setUpWithError() throws {
        continueAfterFailure = false
    }

    func save(_ screen: String, _ state: String) throws {
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let group = docs.appendingPathComponent("gallery/" + screen + "/" + state)
        try FileManager.default.createDirectory(at: group, withIntermediateDirectories: true)
        let path = group.appendingPathComponent("iphone.png")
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
        try png.write(to: path)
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

extension XCUIElement {
    // XCTest waits a polling interval before its first check.
    func appears(within timeout: TimeInterval) -> Bool {
        exists || waitForExistence(timeout: timeout)
    }

    func disappears(within timeout: TimeInterval) -> Bool {
        !exists || waitForNonExistence(timeout: timeout)
    }
}
