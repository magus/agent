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
        XCTAssertFalse(row.exists)
        XCTAssertTrue(row.appears(within: 12))
        XCTAssertFalse(app.buttons["Create workspace"].exists)
        if expects_tool_badge {
            XCUIDevice.shared.press(.home)
            app.activate()
            XCTAssertTrue(row.appears(within: 2))

            app.terminate()
            app.launch()
            XCTAssertFalse(row.exists)
            app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
            XCTAssertFalse(row.appears(within: 1))
            XCTAssertTrue(row.appears(within: 12))
        }
        XCTAssertEqual(row.label.contains("Tool"), expects_tool_badge)
        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertFalse(app.buttons[action].exists)
        }
    }
}
