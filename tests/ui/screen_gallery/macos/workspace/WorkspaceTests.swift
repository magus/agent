import XCTest

@MainActor
final class WorkspaceTests: ScreenCapture {
    func test_workspace_role_tool() throws {
        check_member(expects_tool_badge: true)
        try save("agent/workspace", "workspace_role_tool")
    }

    func test_workspace_role_none() throws {
        check_member(expects_tool_badge: false)
        try save("agent/workspace", "workspace_role_none")
    }

    private func check_member(expects_tool_badge: Bool) {
        let text = expects_tool_badge ? "Studio Mac, Connected, Tool" : "Studio Mac, Connected"
        XCTAssertTrue(app.staticTexts[text].waitForExistence(timeout: 5))

        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertFalse(app.buttons[action].exists)
        }
    }
}
