import XCTest

@MainActor
final class WelcomeTests: ScreenCapture {
    func test_welcome() throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()

        assert_welcome()
        let error = app.buttons["Service unavailable"]
        XCTAssertFalse(error.exists)
        try save("agent/welcome", "initial")

        let background = app.coordinate(withNormalizedOffset: CGVector(dx: 0.15, dy: 0.65))
        let target = app.coordinate(withNormalizedOffset: CGVector(dx: 0.8, dy: 0.21))
        background.press(forDuration: 0.25, thenDragTo: target)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.36)).tap()

        for title in ["Create workspace", "Join workspace"] {
            let button = app.buttons[title]
            XCTAssertTrue(button.isEnabled)
            XCTAssertTrue(button.isHittable)
        }

        app.buttons["Join workspace"].tap()
        XCTAssertTrue(error.appears(within: 5))
        // The temporary message has its own window above Welcome.
        XCTAssertEqual(app.windows.count, 2)
        XCTAssertTrue(app.buttons["Create workspace"].isEnabled)
        XCTAssertTrue(app.buttons["Join workspace"].isEnabled)
        try save("agent/welcome", "startup_error")

        app.buttons["Create workspace"].tap()
        XCTAssertTrue(app.navigationBars["Secret key"].appears(within: 5))
        XCTAssertFalse(error.exists)

        app.terminate()
        app.launch()

        XCTAssertFalse(app.buttons["Create workspace"].exists)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertFalse(app.buttons["Create workspace"].appears(within: 1))
        assert_welcome()

        app.terminate()
        app.launchEnvironment["AGENT_DISABLE_WELCOME_METAL"] = "1"
        app.launch()
        assert_welcome()

        app.buttons["Join workspace"].tap()
        XCTAssertTrue(app.buttons["Request access"].appears(within: 5))
        try save("agent/join_workspace", "initial_static")
    }

    private func assert_welcome() {
        XCTAssertTrue(app.buttons["Create workspace"].appears(within: 15))
        XCTAssertTrue(app.staticTexts["Agent"].exists)
        XCTAssertTrue(app.buttons["Join workspace"].exists)
        XCTAssertFalse(app.buttons["Retry"].exists)
        XCTAssertEqual(app.windows.count, 1)
    }
}
