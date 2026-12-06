import XCTest

@MainActor
final class Splash: ScreenCapture {
    func test_splash() throws {
        assert_splash()
        app.terminate()
        app.launch()
        assert_splash()
        try save("agent/splash", "initial")
    }

    private func assert_splash() {
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 10))
        XCTAssertTrue(app.windows.firstMatch.waitForExistence(timeout: 10))
        XCTAssertEqual(app.windows.count, 1)
        XCTAssertEqual(app.buttons.count, 0)
        XCTAssertEqual(app.staticTexts.count, 0)
        XCTAssertEqual(app.textFields.count, 0)
    }
}
