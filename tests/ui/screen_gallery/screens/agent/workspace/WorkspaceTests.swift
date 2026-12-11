import XCTest

@MainActor
final class WorkspaceTests: ScreenCapture {
    func test_tool() throws { try check_member(tool: true) }
    func test_member() throws { try check_member(tool: false) }

    private func check_member(tool: Bool) throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()

        let row = app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "iPhone", "Connected")).firstMatch
        XCTAssertTrue(row.waitForExistence(timeout: 5))
        XCTAssertEqual(row.label.contains("Tool"), tool)
        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertFalse(app.buttons[action].exists)
        }

        try save("agent/workspace", tool ? "tool" : "member")
    }
}
