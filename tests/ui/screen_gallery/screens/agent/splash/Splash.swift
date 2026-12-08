import XCTest

@MainActor
final class Splash: ScreenCapture {
    func test_splash() throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()

        XCTAssertTrue(app.staticTexts["Service unavailable"].waitForExistence(timeout: 15))
        XCTAssertFalse(app.buttons["Create workspace"].exists)
        try save("agent/splash", "startup_error")

        app.buttons["Retry"].tap()
        assert_welcome()
        try save("agent/splash", "initial")

        for title in ["Create workspace", "Join workspace"] {
            let button = app.buttons[title]
            XCTAssertTrue(button.isEnabled)
            XCTAssertTrue(button.isHittable)
            if title == "Join workspace" { button.press(forDuration: 0.4) }
        }

        app.terminate()
        app.launch()
        assert_welcome()
    }

    private func assert_welcome() {
        XCTAssertTrue(app.buttons["Create workspace"].waitForExistence(timeout: 15))
        XCTAssertTrue(app.staticTexts["Agent"].exists)
        XCTAssertTrue(app.buttons["Join workspace"].exists)
        XCTAssertFalse(app.buttons["Retry"].exists)
        XCTAssertEqual(app.windows.count, 1)
    }
}
