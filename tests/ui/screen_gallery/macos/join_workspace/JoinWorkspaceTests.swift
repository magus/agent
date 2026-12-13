import XCTest

@MainActor
final class JoinWorkspaceTests: ScreenCapture {
    func test_join_workspace() async throws {
        let join = app.buttons["Join workspace"]
        XCTAssertTrue(join.appears(within: 10))
        join.click()

        let request = app.buttons["Request access"]
        XCTAssertFalse(request.isEnabled)
        try save("agent/join_workspace", "initial")

        let field = app.textFields["Invite link"]
        let partial = "agent://workspace/invite/0000"
        field.click()
        field.typeText(partial)
        XCTAssertEqual(field.value as? String, partial)
        XCTAssertFalse(request.isEnabled)
        try save("agent/join_workspace", "invite_partial")

        let prefix = "agent://workspace/invite/00000000-0000-4000-8000-00000000000"
        let tool = try XCTUnwrap(URL(string: prefix + "2"))
        try await open_link(tool)
        let lookup_failure = app.buttons["Failed to load workspace"]
        XCTAssertTrue(lookup_failure.appears(within: 5))
        try save("agent/join_workspace", "unavailable")

        try await open_link(tool)
        XCTAssertTrue(app.staticTexts["Tool"].appears(within: 5))
        XCTAssertTrue(request.isEnabled)

        let invite = try XCTUnwrap(URL(string: prefix + "1"))
        try await open_link(invite)

        // Both invites have the same title. Wait for the previous permission to clear.
        XCTAssertTrue(app.staticTexts["Tool"].disappears(within: 5))
        let title = app.staticTexts["Join Studio"]
        XCTAssertTrue(title.appears(within: 5))
        XCTAssertTrue(app.staticTexts["A workspace admin needs to approve your request."].exists)
        XCTAssertFalse(app.staticTexts["Tool"].exists)
        try save("agent/join_workspace", "invite")

        request.click()
        XCTAssertTrue(app.buttons["Failed to request access"].appears(within: 5))
        try save("agent/join_workspace", "failed")
        request.click()
        XCTAssertTrue(request.disappears(within: 5))

        join.click()
        let use_key = app.buttons["Use a secret key"]
        use_key.click()
        let key = app.secureTextFields["Secret key"]
        let link = app.buttons["Link device"]
        XCTAssertFalse(link.isEnabled)
        try save("agent/join_workspace", "key_input")

        key.click()
        key.typeText("JoinGallery")
        XCTAssertFalse(link.isEnabled)
        try save("agent/join_workspace", "key_partial")

        key.typeText("FixtureOnly")
        XCTAssertTrue(lookup_failure.appears(within: 5))
        try save("agent/join_workspace", "key_unavailable")
        lookup_failure.click()

        app.buttons["Use an invite"].click()
        use_key.click()
        key.click()
        key.typeText("JoinGalleryFixtureOnly")
        XCTAssertTrue(title.appears(within: 5))
        XCTAssertTrue(app.staticTexts["Admin"].exists)
        XCTAssertTrue(app.staticTexts["This device can join without approval."].exists)
        try save("agent/join_workspace", "key")

        link.click()
        let failure = app.buttons["Failed to link device"]
        XCTAssertTrue(failure.appears(within: 5))
        try save("agent/join_workspace", "key_failed")
        failure.click()
        link.click()
        XCTAssertTrue(app.buttons["Devices"].appears(within: 5))
    }
}
