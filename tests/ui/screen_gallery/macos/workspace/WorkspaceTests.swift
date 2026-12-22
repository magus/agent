import XCTest

@MainActor
final class WorkspaceTests: ScreenCapture {
    func test_workspace_role_tool() throws {
        let row = app.staticTexts["Studio Mac, Connected, Tool"]
        XCTAssertFalse(row.exists)
        check_member(row)
        try save("agent/workspace", "workspace_role_tool")
    }

    func test_workspace_role_none() throws {
        let row = app.staticTexts["Studio Mac, Connected"]
        XCTAssertFalse(row.exists)
        start_after_welcome()
        check_member(row)
        try save("agent/workspace", "workspace_role_none")
    }

    private func check_member(_ row: XCUIElement) {
        XCTAssertTrue(row.appears(within: 12))
        XCTAssertFalse(app.buttons["Create workspace"].exists)

        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertFalse(app.buttons[action].exists)
        }
    }
}
