import XCTest

@MainActor
final class WorkspacesTests: ScreenCapture {
    func test_workspaces() throws {
        #if os(iOS)
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()
        #endif

        let approved = app.buttons["Amber Grove"]
        XCTAssertTrue(approved.appears(within: 15))
        try save("agent/workspaces", "approved")
        press(approved)

        let current = app.buttons["Amber Grove, switch workspace"]
        XCTAssertTrue(current.appears(within: 12))
        press(current)

        let add = app.buttons["Add workspace"]
        XCTAssertTrue(add.appears(within: 5))
        XCTAssertTrue(app.buttons["Amber Grove"].isSelected)
        try save("agent/workspaces", "picker")
        press(add)

        let create = app.buttons["Create workspace"]
        XCTAssertTrue(create.appears(within: 5))
        XCTAssertTrue(app.buttons["Join workspace"].exists)
        try save("agent/workspaces", "add")

        #if os(macOS)
        let outside = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.1, dy: 0.5))
        outside.click()
        XCTAssertTrue(add.appears(within: 5))
        outside.click()
        XCTAssertTrue(add.disappears(within: 5))
        press(current)
        press(add)
        press(app.buttons["Back"])
        #else
        press(app.buttons["Back"])
        XCTAssertTrue(add.appears(within: 5))
        press(add)
        XCTAssertTrue(create.appears(within: 5))
        let grabber = app.buttons["Sheet Grabber"]
        let origin = grabber.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        origin.press(forDuration: 0.1, thenDragTo: origin.withOffset(CGVector(dx: 0, dy: 175)))
        #endif
        let other = app.buttons["Quiet Lake"]
        XCTAssertTrue(other.appears(within: 5))
        #if os(iOS)
        other.swipeUp()
        XCTAssertTrue(approved.appears(within: 3), app.debugDescription)
        XCTAssertTrue(approved.isSelected)

        // Cover a flick that can end before UIKit reports a move.
        other.swipeUp(velocity: XCUIGestureVelocity(rawValue: 4_000))
        XCTAssertTrue(approved.isSelected)
        #endif
        press(other)
        let switched = app.buttons["Quiet Lake, switch workspace"]
        XCTAssertTrue(switched.appears(within: 5))
        press(switched)
        XCTAssertTrue(other.appears(within: 5))
        XCTAssertTrue(other.isSelected)

        press(add)
        press(create)
        XCTAssertTrue(app.buttons["I saved my key"].appears(within: 5))
        press(app.buttons["Back"])
        XCTAssertTrue(switched.appears(within: 5))
        XCTAssertFalse(add.exists)
        XCTAssertFalse(create.exists)

        press(switched)
        press(add)
        press(app.buttons["Join workspace"])
        XCTAssertTrue(app.textFields["Invite link"].appears(within: 5))
        press(app.buttons["Back"])
        XCTAssertTrue(switched.appears(within: 5))
        XCTAssertFalse(add.exists)
        XCTAssertFalse(create.exists)
    }

    private func press(_ button: XCUIElement) {
        #if os(macOS)
        button.short_click()
        #else
        button.tap()
        #endif
    }
}
