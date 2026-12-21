import XCTest

@MainActor
final class WorkspaceSettingsTests: ScreenCapture {
    private let screen = "agent/workspace_settings"

    func test_workspace_settings() throws {
        #if os(iOS)
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()
        #endif

        let settings = app.buttons["Settings"]
        XCTAssertTrue(settings.appears(within: 15))
        press(settings)
        let edit = app.buttons["Edit workspace name"]
        XCTAssertTrue(edit.appears(within: 5))
        let title = app.staticTexts["Settings"]
        XCTAssertTrue(title.exists)
        try save(screen, "initial")

        // The service rejects the first rename. Saving unchanged must leave that failure unused.
        let submit = app.buttons["Save name"]
        press(edit)
        XCTAssertTrue(submit.appears(within: 5))
        #if os(iOS)
        // The keyboard lifts the sheet after the checkmark appears.
        let keyboard = app.keyboards.firstMatch
        XCTAssertTrue(keyboard.appears(within: 5))
        #endif
        press(submit)
        XCTAssertTrue(edit.appears(within: 5))
        XCTAssertFalse(app.buttons["Failed to rename workspace"].exists)
        #if os(iOS)
        XCTAssertTrue(keyboard.disappears(within: 5))
        #endif

        press(edit)
        let field = app.textFields["Workspace name"]
        XCTAssertTrue(field.appears(within: 5))
        #if os(macOS)
        field.typeKey("a", modifierFlags: .command)
        field.typeKey(.delete, modifierFlags: [])
        #else
        let original = try XCTUnwrap(field.value as? String)
        field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: original.count))
        #endif
        XCTAssertFalse(submit.isEnabled)
        field.typeText("Quiet Lake")
        #if os(iOS)
        title.tap()
        XCTAssertTrue(keyboard.disappears(within: 3))
        XCTAssertTrue(submit.isEnabled)
        #endif
        try save(screen, "editing")
        press(submit)
        let failed = app.buttons["Failed to rename workspace"]
        XCTAssertTrue(failed.appears(within: 5))
        XCTAssertEqual(field.value as? String, "Quiet Lake")
        try save(screen, "rename_failed")
        press(submit)
        XCTAssertTrue(edit.appears(within: 5))
        XCTAssertTrue(app.staticTexts["Quiet Lake"].exists)

        let replace = app.buttons["Replace secret key"]
        press(replace)
        let key = app.staticTexts["workspace-secret-key"]
        XCTAssertTrue(key.appears(within: 5))
        let discarded = try XCTUnwrap(key.value as? String)
        press(app.buttons["Cancel"])
        XCTAssertTrue(replace.appears(within: 5))
        press(replace)
        let confirm = app.buttons["I saved my key"]
        XCTAssertTrue(confirm.appears(within: 5))
        XCTAssertFalse(confirm.isEnabled)
        let saved = try XCTUnwrap(key.value as? String)
        XCTAssertNotEqual(discarded, saved)
        XCTAssertEqual(saved.count, 22)
        XCTAssertTrue(confirm.wait(for: \.isEnabled, toEqual: true, timeout: 6))
        try save_key(screen, "key_initial", key: key)
        press(app.buttons["Copy secret key"])
        XCTAssertTrue(app.buttons["Secret key copied"].exists)
        XCTAssertTrue(app.buttons["Copy secret key"].appears(within: 5))

        press(confirm)
        let activate = app.buttons["Replace key"]
        XCTAssertTrue(activate.appears(within: 5))
        try save_key(screen, "key_ready", key: key)
        press(activate)
        XCTAssertTrue(app.buttons["Failed to replace secret key"].appears(within: 5))
        XCTAssertEqual(key.value as? String, saved)
        try save_key(screen, "key_failed", key: key)
        press(activate)
        XCTAssertTrue(activate.disappears(within: 5))
        XCTAssertTrue(app.buttons["Quiet Lake, switch workspace"].appears(within: 5))
    }

    private func press(_ button: XCUIElement) {
        #if os(macOS)
        button.short_click()
        #else
        button.tap()
        #endif
    }
}
