import XCTest

@MainActor
final class WorkspaceTests: ScreenCapture {
    func test_workspace_role_tool() throws {
        try check_member(expects_tool_badge: true)
        try save("agent/workspace", "workspace_role_tool")
    }

    func test_workspace_role_none() throws {
        try check_member(expects_tool_badge: false)
        try save("agent/workspace", "workspace_role_none")
    }

    private func check_member(expects_tool_badge: Bool) throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()

        let row = app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "iPhone", "Connected")).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 5))
        XCTAssertEqual(row.label.contains("Tool"), expects_tool_badge)
        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertFalse(app.buttons[action].exists)
        }
    }
}
