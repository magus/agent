import XCTest

@MainActor
final class SecretKeyTests: ScreenCapture {
    func test_secret_key() throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()

        let create = app.buttons["Create workspace"]
        XCTAssertTrue(create.appears(within: 15))
        create.tap()
        let key = app.staticTexts["workspace-secret-key"]
        let discarded = try XCTUnwrap(key.value as? String)
        let bar = app.navigationBars["Secret key"]
        bar.buttons["Back"].tap()
        XCTAssertTrue(create.appears(within: 3))
        create.tap()

        let swiped = try XCTUnwrap(key.value as? String)
        let edge = app.coordinate(withNormalizedOffset: CGVector(dx: 0.005, dy: 0.50))
        let destination = app.coordinate(withNormalizedOffset: CGVector(dx: 0.85, dy: 0.50))
        edge.press(forDuration: 0.05, thenDragTo: destination)
        XCTAssertTrue(create.appears(within: 3))
        create.tap()

        let confirm = app.buttons["I saved my key"]
        XCTAssertFalse(confirm.isEnabled)
        XCTAssertTrue(confirm.wait(for: \.isEnabled, toEqual: true, timeout: 5))

        let saved = try XCTUnwrap(key.value as? String)
        XCTAssertEqual(saved.count, 22)
        XCTAssertNotEqual(saved, discarded)
        XCTAssertNotEqual(saved, swiped)
        try capture("initial", key: key)

        app.buttons["Copy secret key"].tap()
        XCTAssertTrue(app.buttons["Secret key copied"].exists)
        XCTAssertTrue(app.buttons["Copy secret key"].appears(within: 5))

        confirm.tap()
        XCTAssertTrue(create.appears(within: 3))
        try capture("ready", key: key)
        create.tap()
        let failure = app.buttons["Failed to create workspace"]
        XCTAssertTrue(failure.appears(within: 10))
        XCTAssertEqual(key.value as? String, saved)
        try capture("failed", key: key)
        let back = bar.buttons["Back"]
        XCTAssertTrue(back.isHittable)
        XCTAssertEqual(failure.frame.midY, back.frame.midY, accuracy: 1)
        failure.tap()

        // The message leaves the accessibility tree before its overlay stops handling touches.
        XCTAssertTrue(app.windows.element(boundBy: 1).disappears(within: 2))
        XCTAssertTrue(bar.staticTexts["Secret key"].appears(within: 3))

        let retry = ContinuousClock.now
        create.tap()

        let confirmation = app.buttons["Workspace created"]
        XCTAssertTrue(confirmation.appears(within: 10))
        XCTAssertFalse(key.exists)
        try save("agent/secret_key", "created")

        XCTAssertTrue(confirmation.isHittable)
        confirmation.swipeUp()
        XCTAssertTrue(confirmation.disappears(within: 2))

        let elapsed = retry.duration(to: .now)
        XCTAssertLessThan(elapsed, .seconds(4), "The toast may have expired automatically")

        XCTAssertTrue(app.buttons["Devices"].appears(within: 5))
        XCTAssertTrue(app.buttons["Devices"].isEnabled)
        app.buttons["Devices"].tap()
        try save("agent/workspace", "workspace_role_admin")
    }

    private func capture(_ state: String, key: XCUIElement) throws {
        try save("agent/secret_key", state)

        let frame = key.frame
        let scale = UIScreen.main.scale
        let bounds = [frame.minX, frame.minY, frame.width, frame.height].map { $0 * scale }
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let file = docs.appendingPathComponent("gallery/agent/secret_key/" + state + "/iphone.key.json")
        try JSONEncoder().encode(bounds).write(to: file)
    }
}
