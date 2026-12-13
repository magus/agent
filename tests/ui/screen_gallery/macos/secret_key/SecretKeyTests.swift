import AppKit
import XCTest

@MainActor
final class SecretKeyTests: ScreenCapture {
    func test_secret_key() throws {
        let create = app.buttons["Create workspace"]
        XCTAssertTrue(create.waitForExistence(timeout: 10))
        create.click()

        let key = app.staticTexts["workspace-secret-key"]
        let copy = app.buttons["Copy secret key"]
        copy.click()
        let discarded = try XCTUnwrap(NSPasteboard.general.string(forType: .string))
        XCTAssertEqual(discarded.count, 22)
        app.buttons["Back"].click()
        create.click()

        let confirm = app.buttons["I saved my key"]
        XCTAssertFalse(confirm.isEnabled)
        XCTAssertTrue(confirm.wait(for: \.isEnabled, toEqual: true, timeout: 6))
        try capture("initial", key: key)

        copy.click()
        XCTAssertTrue(app.buttons["Secret key copied"].exists)
        let saved = try XCTUnwrap(NSPasteboard.general.string(forType: .string))
        XCTAssertEqual(saved.count, 22)
        XCTAssertNotEqual(saved, discarded)
        XCTAssertEqual(key.value as? String, saved)
        XCTAssertTrue(copy.waitForExistence(timeout: 5))

        confirm.click()
        XCTAssertTrue(create.waitForExistence(timeout: 3))
        try capture("ready", key: key)
        create.click()

        XCTAssertTrue(app.buttons["Failed to create workspace"].waitForExistence(timeout: 8))
        XCTAssertEqual(key.value as? String, saved)
        try capture("failed", key: key)
        create.click()

        let toast = app.buttons["Workspace created"]
        XCTAssertTrue(toast.waitForExistence(timeout: 8))
        try save("agent/secret_key", "created")

        XCTAssertTrue(toast.waitForNonExistence(timeout: 6))
        for action in ["Devices", "Clients", "Settings"] {
            XCTAssertTrue(app.buttons[action].isEnabled)
        }
        try save("agent/workspace", "workspace_role_admin")
    }

    private func capture(_ state: String, key: XCUIElement) throws {
        let directory = try save("agent/secret_key", state)
        let window = app.windows.firstMatch.frame
        let frame = key.frame.offsetBy(dx: -window.minX, dy: -window.minY)
        let bounds = [frame.minX, frame.minY, frame.width, frame.height].map { $0 * 2 }
        try JSONEncoder().encode(bounds).write(to: directory.appendingPathComponent("macos.key.json"))
    }
}
