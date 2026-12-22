import XCTest

@MainActor
final class WorkspaceTests: ScreenCapture {
    func test_workspace_role_tool() throws {
        app.launch()
        let row = member_row
        XCTAssertFalse(row.exists)
        XCTAssertTrue(row.appears(within: 12))
        XCTAssertFalse(app.buttons["Create workspace"].exists)

        XCUIDevice.shared.press(.home)
        app.activate()
        XCTAssertTrue(row.appears(within: 2))

        app.terminate()
        app.launch()
        XCTAssertFalse(row.exists)
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertFalse(row.appears(within: 1))

        check_member(expects_tool_badge: true)
        try save("agent/workspace", "workspace_role_tool")
    }

    func test_workspace_role_none() throws {
        start_after_welcome()
        check_member(expects_tool_badge: false)
        try save("agent/workspace", "workspace_role_none")
    }

    private var member_row: XCUIElement {
        let label = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "iPhone", "Connected")
        return app.descendants(matching: .any).matching(label).firstMatch
    }

    private func check_member(expects_tool_badge: Bool) {
        let row = member_row
        XCTAssertTrue(row.appears(within: 12))
        XCTAssertFalse(app.buttons["Create workspace"].exists)
        XCTAssertEqual(row.label.contains("Tool"), expects_tool_badge)
        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertFalse(app.buttons[action].exists)
        }
    }
}
