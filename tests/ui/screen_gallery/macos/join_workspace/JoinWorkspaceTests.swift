import XCTest

@MainActor
final class JoinWorkspaceTests: ScreenCapture {
    func test_join_workspace() async throws {
        start_after_welcome()
        let join = app.buttons["Join workspace"]
        XCTAssertTrue(join.appears(within: 10))
        join.short_click()

        let request = app.buttons["Request access"]
        XCTAssertFalse(request.isEnabled)
        try save("agent/join_workspace", "initial")

        let field = app.textFields["Invite link"]
        let partial = "agent://workspace/invite/0000"
        field.short_click()
        field.typeText(partial)
        XCTAssertEqual(field.value as? String, partial)
        XCTAssertFalse(request.isEnabled)
        try save("agent/join_workspace", "invite_partial")

        let prefix = "agent://workspace/invite/00000000-0000-4000-8000-00000000000"
        let tool = try XCTUnwrap(URL(string: prefix + "2"))
        try await open_link(tool)
        let lookup_failure = app.buttons["Failed to load workspace"]
        XCTAssertTrue(lookup_failure.appears(within: 5))
        XCTAssertTrue(field.isEnabled)

        try await open_link(tool)
        XCTAssertTrue(app.staticTexts["Tool"].appears(within: 5))
        XCTAssertTrue(request.isEnabled)

        let unknown = try XCTUnwrap(URL(string: prefix + "3"))
        try await open_link(unknown)
        let not_recognized = app.buttons["Invite not recognized"]
        XCTAssertTrue(not_recognized.appears(within: 5))
        XCTAssertTrue(field.isEnabled)
        XCTAssertFalse(request.isEnabled)

        let invite = try XCTUnwrap(URL(string: prefix + "1"))
        try await open_link(invite)

        let title = app.staticTexts["Join Studio"]
        XCTAssertTrue(title.appears(within: 5))
        XCTAssertTrue(not_recognized.disappears(within: 2))
        XCTAssertTrue(app.staticTexts["A workspace admin needs to approve your request."].exists)
        XCTAssertFalse(app.staticTexts["Tool"].exists)
        try save("agent/join_workspace", "invite")

        request.short_click()
        XCTAssertTrue(app.buttons["Failed to request access"].appears(within: 5))
        request.short_click()
        let cancel = app.buttons["Cancel request for Studio"]
        XCTAssertTrue(cancel.appears(within: 5))
        XCTAssertFalse(request.exists)
        try save("agent/workspaces", "pending")
        cancel.short_click()
        XCTAssertTrue(join.appears(within: 5))
        join.short_click()
        let use_key = app.buttons["Use a secret key"]
        use_key.short_click()
        let key = app.secureTextFields["Secret key"]
        let link = app.buttons["Link device"]
        XCTAssertFalse(link.isEnabled)
        try save("agent/join_workspace", "key_input")

        key.short_click()
        key.typeText("JoinGallery")
        XCTAssertFalse(link.isEnabled)
        try save("agent/join_workspace", "key_partial")

        key.typeText("FixtureOnly")
        XCTAssertTrue(lookup_failure.appears(within: 5))
        XCTAssertTrue(key.isEnabled)
        lookup_failure.dismiss_toast()

        app.buttons["Use an invite"].short_click()
        use_key.short_click()
        key.short_click()
        key.typeText("JoinGalleryFixtureOnly ")
        XCTAssertTrue(title.appears(within: 5))
        XCTAssertTrue(app.staticTexts["Admin"].exists)
        XCTAssertTrue(app.staticTexts["This device can join without approval."].exists)
        try save("agent/join_workspace", "key")

        link.short_click()
        let failure = app.buttons["Failed to link device"]
        XCTAssertTrue(failure.appears(within: 5))
        failure.dismiss_toast()
        XCTAssertTrue(link.isEnabled)

        link.short_click()
        let approved = app.buttons["Studio"]
        XCTAssertTrue(approved.appears(within: 5))
        approved.short_click()
        XCTAssertTrue(app.buttons["Devices"].appears(within: 5))
    }
}
