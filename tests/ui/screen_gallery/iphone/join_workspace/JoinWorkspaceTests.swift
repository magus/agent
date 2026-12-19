import UIKit
import UniformTypeIdentifiers
import XCTest

@MainActor
final class JoinWorkspaceTests: ScreenCapture {
    func test_join_workspace() throws {
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"])
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()

        let join = app.buttons["Join workspace"]
        XCTAssertTrue(join.appears(within: 15))
        join.tap()
        let request = app.buttons["Request access"]
        XCTAssertFalse(request.isEnabled)
        try save("agent/join_workspace", "initial")

        let prefix = "agent://workspace/invite/00000000-0000-4000-8000-00000000000"
        let field = app.textFields["Invite link"]
        field.tap()
        field.typeText("agent://workspace/invite/0000")
        XCTAssertFalse(app.staticTexts["Invalid invite link"].exists)
        XCTAssertFalse(request.isEnabled)

        let title_y = app.staticTexts["Join workspace"].frame.minY
        XCTAssertGreaterThan(title_y, app.frame.height * 0.2)
        try save("agent/join_workspace", "invite_partial")

        app.open(try XCTUnwrap(URL(string: prefix + "2")))
        let lookup_failure = app.buttons["Failed to load workspace"]
        XCTAssertTrue(lookup_failure.appears(within: 5))

        // The toast enters the accessibility tree while it is sliding in.
        try save("agent/join_workspace", "unavailable")
        let toast_y = lookup_failure.frame.midY
        XCTAssertLessThan(toast_y, app.frame.height * 0.15)
        XCTAssertFalse(app.buttons["Retry"].exists)
        XCTAssertFalse(request.isEnabled)
        lookup_failure.tap()
        XCTAssertTrue(lookup_failure.disappears(within: 2))
        XCTAssertTrue(field.isEnabled)

        app.open(try XCTUnwrap(URL(string: prefix + "2")))
        XCTAssertTrue(app.staticTexts["Tool"].appears(within: 5))
        XCTAssertTrue(request.isEnabled)
        XCTAssertFalse(field.exists)

        XCTAssertFalse(app.buttons["Change invite link"].exists)
        XCTAssertFalse(app.buttons["Use a secret key"].exists)
        let title = app.staticTexts["Join Studio"]
        let grip = title.coordinate(withNormalizedOffset: .zero).withOffset(CGVector(dx: 100, dy: -16))
        let bottom = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.98))
        grip.press(forDuration: 0.1, thenDragTo: bottom)
        XCTAssertTrue(title.disappears(within: 5))
        XCTAssertTrue(join.isHittable || join.wait(for: \.isHittable, toEqual: true, timeout: 5))
        join.tap()
        XCTAssertTrue(field.appears(within: 5))
        XCTAssertFalse(request.isEnabled)
        field.tap()
        field.typeText(prefix + "1")
        XCTAssertTrue(app.staticTexts["Join Studio"].appears(within: 5))
        XCTAssertFalse(field.exists)
        XCTAssertTrue(request.isEnabled)
        XCTAssertFalse(app.staticTexts["Access"].exists)
        XCTAssertTrue(app.staticTexts["A workspace admin needs to approve your request."].exists)
        try save_join_preview("invite", button: request)
        request.tap()
        let failed = app.buttons["Failed to request access"]
        XCTAssertTrue(failed.appears(within: 5))
        try save("agent/join_workspace", "failed")
        XCTAssertEqual(failed.frame.midY, toast_y, accuracy: 2)
        failed.tap()
        request.tap()
        let cancel = app.buttons["Cancel request for Studio"]
        XCTAssertTrue(cancel.appears(within: 5))
        XCTAssertFalse(request.exists)
        try save("agent/workspaces", "pending")
        cancel.tap()
        XCTAssertTrue(join.appears(within: 5))
        join.tap()
        app.buttons["Use a secret key"].tap()
        let key = app.secureTextFields["Secret key"]
        XCTAssertTrue(key.appears(within: 5))
        XCTAssertFalse(app.buttons["Link device"].isEnabled)
        let resting_key_y = key.frame.minY
        try save("agent/join_workspace", "key_input")
        key.tap()
        let partial_key = "JoinGallery"
        key.typeText(partial_key + "\n")
        XCTAssertEqual((key.value as? String)?.count, partial_key.count)
        XCTAssertFalse(app.buttons["Link device"].isEnabled)
        try save("agent/join_workspace", "key_partial")
        app.buttons["Use an invite"].tap()
        app.buttons["Use a secret key"].tap()
        key.tap()
        let secret = "JoinGalleryFixtureOnly"
        key.typeText(secret)
        XCTAssertTrue(lookup_failure.appears(within: 5))
        XCTAssertTrue(app.keyboards.firstMatch.disappears(within: 2))
        let sheet_settled = NSPredicate { _, _ in abs(key.frame.minY - resting_key_y) <= 2 }
        let settled = XCTNSPredicateExpectation(predicate: sheet_settled, object: nil)
        XCTAssertEqual(XCTWaiter.wait(for: [settled], timeout: 2), .completed)
        try save("agent/join_workspace", "key_unavailable")

        lookup_failure.tap()
        XCTAssertTrue(lookup_failure.disappears(within: 2))
        XCTAssertTrue(key.isEnabled)

        let end = key.coordinate(withNormalizedOffset: CGVector(dx: 0.96, dy: 0.5))
        end.tap()
        key.typeText(XCUIKeyboardKey.delete.rawValue)

        // XCTest can return from Delete before the masked value updates.
        let one_deleted = NSPredicate { _, _ in
            (key.value as? String)?.count == secret.count - 1
        }
        let edited = XCTNSPredicateExpectation(predicate: one_deleted, object: nil)
        XCTAssertEqual(XCTWaiter.wait(for: [edited], timeout: 2), .completed)

        // Finish an unknown key, then replace it with one paste.
        key.typeText("x")
        XCTAssertTrue(app.keyboards.firstMatch.disappears(within: 2))
        XCTAssertTrue(key.isEnabled || key.wait(for: \.isEnabled, toEqual: true, timeout: 5))
        XCTAssertEqual((key.value as? String)?.count, secret.count)

        UIPasteboard.general.setItems([[UTType.plainText.identifier: secret]], options: [.localOnly: true])
        end.tap()
        key.typeKey("v", modifierFlags: .command)

        let link = app.buttons["Link device"]
        XCTAssertTrue(link.appears(within: 5))
        XCTAssertTrue(link.isEnabled || link.wait(for: \.isEnabled, toEqual: true, timeout: 5))
        XCTAssertFalse(key.exists)
        XCTAssertFalse(app.buttons["Change secret key"].exists)
        XCTAssertFalse(app.buttons["Use an invite"].exists)
        XCTAssertTrue(app.staticTexts["Admin"].exists)
        XCTAssertFalse(app.staticTexts["Tool"].exists)
        XCTAssertTrue(app.staticTexts["This device can join without approval."].exists)
        try save_join_preview("key", button: link)
        link.tap()
        let link_failure = app.buttons["Failed to link device"]
        XCTAssertTrue(link_failure.appears(within: 5))
        XCTAssertTrue(link.isEnabled)
        try save("agent/join_workspace", "key_failed")
        XCTAssertEqual(link_failure.frame.midY, toast_y, accuracy: 2)

        link_failure.tap()
        link.tap()
        let approved = app.buttons["Studio"]
        XCTAssertTrue(approved.appears(within: 5))
        approved.tap()
        XCTAssertTrue(app.buttons["Devices"].appears(within: 5))
        XCTAssertFalse(link.exists)
    }

    private func save_join_preview(_ state: String, button: XCUIElement) throws {
        // Both previews replace the active text field and dismiss the keyboard.
        XCTAssertTrue(app.keyboards.firstMatch.disappears(within: 2))
        let resting_width = button.frame.width.rounded()

        // Home can suspend the app before the button press returns.
        let background = XCTKVOExpectation(
            keyPath: #keyPath(XCUIApplication.state),
            object: app,
            expectedValue: NSNumber(value: XCUIApplication.State.runningBackground.rawValue)
        )
        XCUIDevice.shared.press(.home)
        XCTAssertEqual(XCTWaiter.wait(for: [background], timeout: 5), .completed)

        // Let SpringBoard finish the transition before reactivating the app.
        XCTAssertTrue(app.wait(for: .runningBackgroundSuspended, timeout: 5))

        // activate() can block on animations before the foreground wait starts.
        let resume = ContinuousClock.now
        app.activate()
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 5))
        let elapsed = resume.duration(to: .now)
        XCTAssertLessThan(elapsed, .seconds(5), "XCTest stalled returning to the \(state) preview")

        // The app reaches the foreground before the sheet finishes zooming in.
        // Capture as soon as it settles. The edge changes when the Home indicator fades.
        let deadline = ProcessInfo.processInfo.systemUptime + 3
        while button.frame.width.rounded() != resting_width {
            if ProcessInfo.processInfo.systemUptime >= deadline {
                XCTFail("The \(state) preview did not finish zooming in")
                return
            }

            Thread.sleep(forTimeInterval: 0.05)
        }

        try save("agent/join_workspace", state)
    }
}
