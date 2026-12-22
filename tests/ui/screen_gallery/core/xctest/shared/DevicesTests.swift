import CoreImage
import XCTest

@MainActor
final class DevicesTests: ScreenCapture {
    private let screen = "agent/devices"

    func test_devices() throws {
        open_devices()
        let phone = app.buttons["edit-phone"]
        let studio = app.buttons["edit-studio"]
        let test = app.buttons["edit-test"]
        let mini = app.buttons["edit-mini"]
        XCTAssertTrue(phone.appears(within: 5))
        XCTAssertLessThan(phone.frame.midY, studio.frame.midY)
        XCTAssertLessThan(studio.frame.midY, test.frame.midY)
        XCTAssertLessThan(test.frame.midY, mini.frame.midY)
        try save(screen, "initial")

        try check_invites()

        let edit_frame = test.frame
        let submit = app.buttons["Save changes"]
        let field = app.textFields["Device name"]
        press(test)
        XCTAssertTrue(field.appears(within: 5))
        try save(screen, "editing")
        XCTAssertEqual(submit.frame.midX, edit_frame.midX, accuracy: 1)
        XCTAssertEqual(submit.frame.midY, edit_frame.midY, accuracy: 1)

        // An unchanged edit closes in place. Opening it again starts from the saved values.
        press(submit)
        XCTAssertTrue(test.appears(within: 5))
        XCTAssertTrue(field.disappears(within: 5))

        press(test)
        XCTAssertTrue(field.appears(within: 5))
        XCTAssertEqual(field.value as? String, "Test Mac")

        try check_conflicting_edit()
        press(test)
        XCTAssertTrue(field.appears(within: 5))
        XCTAssertEqual(field.value as? String, "Design Mac")
        check_switch(app.switches["Admin"], on: false)
        check_switch(app.switches["Tool"], on: false)

        replace_text(field, with: "Mac mini")
        press(app.switches["Tool"])
        press(submit)
        let duplicate = expect_error("Device name already in use")
        try save(screen, "name_taken")
        XCTAssertEqual(field.value as? String, "Mac mini")
        replace_text(field, with: "Office Mac")
        field.typeText("\n")
        XCTAssertTrue(test.appears(within: 5))
        XCTAssertTrue(duplicate.disappears(within: 2))

        press(test)
        XCTAssertTrue(field.appears(within: 5))
        XCTAssertEqual(field.value as? String, "Office Mac")
        press(app.switches["Tool"])
        press(submit)
        let remove = app.buttons["Remove access"]
        XCTAssertTrue(remove.appears(within: 5))
        try save(screen, "remove_tool")
        press(remove)
        XCTAssertTrue(remove.disappears(within: 5))

        press(phone)
        press(app.switches["Admin"])
        press(submit)
        XCTAssertTrue(remove.appears(within: 5))
        try save(screen, "remove_admin")
        press(app.buttons["Cancel"])
        XCTAssertTrue(remove.disappears(within: 5))

        // Switching rows discards the previous draft.
        press(studio)
        press(app.switches["Admin"])
        press(app.switches["Tool"])
        press(submit)
        XCTAssertTrue(remove.appears(within: 5))
        try save(screen, "remove_both")
        press(app.buttons["Cancel"])
        XCTAssertTrue(remove.disappears(within: 5))

        press(phone)
        XCTAssertEqual(field.value as? String, "iPhone")
        check_switch(app.switches["Admin"], on: true)

        press(app.buttons["Back"])
        XCTAssertTrue(app.buttons["Devices"].appears(within: 5))
    }

    func test_device_requests() throws {
        open_devices()
        let approve = app.buttons["Approve"]
        XCTAssertTrue(approve.appears(within: 5))
        XCTAssertGreaterThanOrEqual(approve.frame.height, 44)
        XCTAssertLessThan(approve.frame.midY, app.buttons["edit-phone"].frame.midY)
        try save(screen, "incoming")
        press(approve)
        let approval = expect_error("Failed to approve request")
        try save(screen, "approve_failed")

        // Retrying while the previous error is visible should clear it.
        press(approve)
        XCTAssertTrue(approval.disappears(within: 2))
        XCTAssertTrue(app.buttons["edit-MacBook"].appears(within: 5))

        // A second device now requests access. Denying it leaves the first enrolled.
        press(app.buttons["Deny request"])
        let denial = expect_error("Failed to deny request")
        try save(screen, "deny_failed")
        press(app.buttons["Deny request"])
        XCTAssertTrue(denial.disappears(within: 2))
        XCTAssertTrue(approve.disappears(within: 5))
        XCTAssertTrue(app.buttons["edit-MacBook"].exists)
        XCTAssertFalse(app.buttons["edit-Office Mac"].exists)
    }

    func test_last_admin() throws {
        open_devices()
        let edit = app.buttons["Edit device"]
        XCTAssertTrue(edit.appears(within: 5))
        try save(screen, "last_admin")
        try remove_last_admin()
        let remove = app.buttons["Remove Admin access"]
        let replace = app.buttons["Replace secret key"]
        let key = app.secureTextFields["Secret key"]
        XCTAssertTrue(key.exists)
        XCTAssertFalse(remove.isEnabled)
        XCTAssertLessThan(remove.frame.midY, replace.frame.midY)
        try save(screen, "verify")

        press(key)
        key.typeText("wrong")
        press(remove)
        XCTAssertTrue(app.staticTexts["The key doesn’t match."].appears(within: 5))
        try save(screen, "key_mismatch")

        press(replace)
        let confirmation = app.buttons["I saved my key"]
        XCTAssertTrue(confirmation.appears(within: 5))
        XCTAssertFalse(confirmation.isEnabled)
        press(app.buttons["Cancel"])
        XCTAssertTrue(remove.appears(within: 5))
        XCTAssertFalse(remove.isEnabled)
        press(replace)
        let proposed = app.staticTexts["workspace-secret-key"]
        XCTAssertTrue(proposed.appears(within: 5))
        let replacement = try XCTUnwrap(proposed.value as? String)
        XCTAssertTrue(confirmation.wait(for: \.isEnabled, toEqual: true, timeout: 6))
        press(confirmation)
        press(app.buttons["Replace key"])
        let devices = app.buttons["Devices"]
        XCTAssertTrue(devices.appears(within: 5))
        press(devices)

        try remove_last_admin()
        press(key)
        key.typeText(replacement)
        press(remove)
        #if os(macOS)
        let member = app.staticTexts["Studio Mac, Connected"]
        #else
        let label = NSPredicate(format: "label CONTAINS %@ AND label CONTAINS %@", "iPhone", "Connected")
        let member = app.descendants(matching: .any).matching(label).firstMatch
        #endif
        XCTAssertTrue(member.appears(within: 5))
        XCTAssertFalse(devices.exists)
        XCTAssertFalse(app.buttons["Clients"].exists)
    }

    func test_devices_empty() throws {
        open_devices()
        let failure = expect_error("Failed to load devices")
        try save(screen, "load_failed")
        dismiss_error(failure)
        press(app.buttons["Devices"])
        XCTAssertTrue(app.staticTexts["No devices"].appears(within: 5))
        try save(screen, "empty")
    }

    private func open_devices() {
        start_after_welcome()
        let devices = app.buttons["Devices"]
        XCTAssertTrue(devices.appears(within: 15))
        press(devices)
    }

    private func check_conflicting_edit() throws {
        let submit = app.buttons["Save changes"]
        press(app.switches["Admin"])
        press(submit)
        let failure = expect_error("Failed to save changes")
        try save(screen, "save_failed")
        XCTAssertTrue(submit.exists)

        // Another Admin renames the device before the retry.
        press(submit)
        let conflict = expect_error("Device changed elsewhere")
        try save(screen, "changed")
        XCTAssertFalse(failure.exists)
        dismiss_error(conflict)
        XCTAssertTrue(app.buttons["edit-test"].appears(within: 5))
    }

    private func remove_last_admin() throws {
        let edit = app.buttons["Edit device"]
        XCTAssertTrue(edit.appears(within: 5))
        press(edit)
        let admin = app.switches["Admin"]
        XCTAssertTrue(admin.appears(within: 5))
        check_switch(admin, on: true)
        press(admin)
        check_switch(admin, on: false)
        press(app.buttons["Save changes"])
        XCTAssertTrue(app.buttons["Remove Admin access"].appears(within: 5))
    }

    private func check_invites() throws {
        press(app.buttons["Invite device"])
        XCTAssertTrue(app.staticTexts["invite-link"].appears(within: 5))
        let admin_role = app.switches["Admin"]
        let tool_role = app.switches["Tool"]
        check_switch(admin_role, on: false)
        check_switch(tool_role, on: true)
        try save(screen, "invite")
        let tool = try check_code()

        // A failed change must keep the original Tool link and QR code.
        press(admin_role)
        let failure = expect_error("Failed to create invite")
        try save(screen, "invite_failed")
        XCTAssertEqual(try check_code(), tool)

        press(tool_role)
        let none = try check_code()
        XCTAssertTrue(failure.disappears(within: 2))
        press(admin_role)
        let admin = try check_code()
        check_switch(admin_role, on: true)
        check_switch(tool_role, on: false)
        try save(screen, "invite_admin")
        press(tool_role)
        let both = try check_code()
        XCTAssertEqual(Set([tool, none, admin, both]).count, 4)
        press(tool_role)
        XCTAssertEqual(try check_code(), admin)
        press(app.buttons["Copy link"])
        XCTAssertTrue(app.buttons["Link copied"].appears(within: 3))
        dismiss_invite()
    }

    private func check_switch(_ control: XCUIElement, on: Bool) {
        #if os(macOS)
        XCTAssertEqual(control.value as? Int, on ? 1 : 0)
        #else
        XCTAssertEqual(control.value as? String, on ? "1" : "0")
        #endif
    }

    private func dismiss_invite() {
        #if os(macOS)
        app.typeKey(.escape, modifierFlags: [])
        #else
        let handle = app.buttons["Sheet Grabber"].coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        let bottom = app.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.95))
        handle.press(forDuration: 0.1, thenDragTo: bottom)
        #endif
        XCTAssertTrue(app.staticTexts["invite-link"].disappears(within: 5))
    }

    private func check_code() throws -> String {
        let link = app.staticTexts["invite-link"]
        XCTAssertTrue(link.appears(within: 5))
        #if os(iOS)
        // With large text, the QR code can start below the visible area.
        if !link.isHittable { app.swipeUp() }
        #endif
        let expected = try XCTUnwrap(link.value as? String)
        let image = try XCTUnwrap(CIImage(data: XCUIScreen.main.screenshot().pngRepresentation))
        let detector = try XCTUnwrap(CIDetector(ofType: CIDetectorTypeQRCode, context: nil))
        let code = try XCTUnwrap(detector.features(in: image).first as? CIQRCodeFeature)
        XCTAssertEqual(code.messageString, expected)
        return expected
    }

    private func expect_error(_ label: String) -> XCUIElement {
        let toast = app.buttons[label]
        XCTAssertTrue(toast.appears(within: 5))
        return toast
    }

    private func dismiss_error(_ toast: XCUIElement) {
        if toast.exists { press(toast) }
        XCTAssertTrue(toast.disappears(within: 5))
    }

    private func replace_text(_ field: XCUIElement, with name: String) {
        press(field)
        #if os(macOS)
        field.typeKey("a", modifierFlags: .command)
        #else
        // A tap can land between words at larger text sizes. Select the entire line.
        field.tap(withNumberOfTaps: 3, numberOfTouches: 1)
        #endif
        field.typeText(name)
        XCTAssertEqual(field.value as? String, name)
    }

    private func press(_ element: XCUIElement) {
        #if os(macOS)
        element.short_click()
        #else
        element.tap()
        #endif
    }
}
