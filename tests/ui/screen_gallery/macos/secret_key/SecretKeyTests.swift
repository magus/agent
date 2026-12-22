import AppKit
import XCTest

@MainActor
final class SecretKeyTests: ScreenCapture {
    func test_secret_key() throws {
        start_after_welcome()
        let create = app.buttons["Create workspace"]
        XCTAssertTrue(create.appears(within: 10))
        create.short_click()

        let key = app.staticTexts["workspace-secret-key"]
        let copy = app.buttons["Copy secret key"]
        copy.short_click()
        let discarded = try XCTUnwrap(NSPasteboard.general.string(forType: .string))
        XCTAssertEqual(discarded.count, 22)
        app.buttons["Back"].short_click()
        create.short_click()

        let confirm = app.buttons["I saved my key"]
        XCTAssertFalse(confirm.isEnabled)
        XCTAssertTrue(confirm.wait(for: \.isEnabled, toEqual: true, timeout: 6))
        try save_key("agent/secret_key", "initial", key: key)

        copy.short_click()
        XCTAssertTrue(app.buttons["Secret key copied"].exists)
        let saved = try XCTUnwrap(NSPasteboard.general.string(forType: .string))
        XCTAssertEqual(saved.count, 22)
        XCTAssertNotEqual(saved, discarded)
        XCTAssertEqual(key.value as? String, saved)
        XCTAssertTrue(copy.appears(within: 5))

        confirm.short_click()
        XCTAssertTrue(create.appears(within: 3))
        try save_key("agent/secret_key", "ready", key: key)
        create.short_click()

        XCTAssertTrue(app.buttons["Failed to create workspace"].appears(within: 8))
        XCTAssertEqual(key.value as? String, saved)
        try save_key("agent/secret_key", "failed", key: key)
        create.short_click()

        let toast = app.buttons["Workspace created"]
        XCTAssertTrue(toast.appears(within: 8))
        try save("agent/secret_key", "created")

        XCTAssertTrue(toast.disappears(within: 6))
        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertTrue(app.buttons[action].isEnabled)
        }
        try save("agent/workspace", "workspace_role_admin")
    }
}
