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
        edit_device(test)
        try save(screen, "editing")
        XCTAssertEqual(submit.frame.midX, edit_frame.midX, accuracy: 1)
        XCTAssertEqual(submit.frame.midY, edit_frame.midY, accuracy: 1)

        // An unchanged edit closes in place. Opening it again starts from the saved values.
        press(submit)
        XCTAssertTrue(test.appears(within: 5))
        XCTAssertTrue(field.disappears(within: 5))

        edit_device(test)
        XCTAssertEqual(field.value as? String, "Test Mac")

        check_conflicting_edit()
        edit_device(test)
        XCTAssertEqual(field.value as? String, "Design Mac")
        check_switch(app.switches["Admin"], on: false)
        check_switch(app.switches["Tool"], on: false)

        replace_text(field, with: "Mac mini")
        change_access("Tool", on: true)
        press(submit)
        let duplicate = expect_error("Device name already in use")
        XCTAssertEqual(field.value as? String, "Mac mini")
        replace_text(field, with: "Office Mac")
        field.typeText("\n")
        XCTAssertTrue(test.appears(within: 5))
        XCTAssertTrue(duplicate.disappears(within: 2))

        edit_device(test)
        XCTAssertEqual(field.value as? String, "Office Mac")
        change_access("Tool", on: false)
        press(submit)
        let remove = app.buttons["Remove access"]
        XCTAssertTrue(remove.appears(within: 5))
        XCTAssertTrue(app.staticTexts["Remove Tool access?"].exists)
        try save(screen, "remove_tool")
        press_settings_shortcut()
        press(remove)
        XCTAssertTrue(remove.disappears(within: 5))
        check_settings_closed()

        edit_device(phone)
        change_access("Admin", on: false)
        press(submit)
        XCTAssertTrue(remove.appears(within: 5))
        XCTAssertTrue(app.staticTexts["Remove Admin access?"].exists)
        try save(screen, "remove_admin")
        press(app.buttons["Cancel"])
        XCTAssertTrue(remove.disappears(within: 5))

        // Switching rows discards the previous draft.
        edit_device(studio)
        change_access("Admin", on: false)
        change_access("Tool", on: false)
        press(submit)
        XCTAssertTrue(remove.appears(within: 5))
        XCTAssertTrue(app.staticTexts["Remove Admin and Tool access?"].exists)
        try save(screen, "remove_both")
        press(app.buttons["Cancel"])
        XCTAssertTrue(remove.disappears(within: 5))

        edit_device(phone)
        XCTAssertEqual(field.value as? String, "iPhone")
        check_switch(app.switches["Admin"], on: true)

        press(app.buttons["Back"])
        XCTAssertTrue(app.buttons["Devices"].appears(within: 5))
    }

    func test_loading() throws {
        #if os(macOS)
        XCTAssertTrue(NSWorkspace.shared.accessibilityDisplayShouldReduceMotion)
        #else
        XCTAssertTrue(UIAccessibility.isReduceMotionEnabled)
        app.launch()
        #endif

        let workspaces = app.otherElements["Loading workspaces"]
        XCTAssertTrue(workspaces.appears(within: 10))
        XCTAssertFalse(app.buttons["Create workspace"].exists)
        XCTAssertFalse(app.buttons["Join workspace"].exists)
        try save("agent/welcome", "loading")
        try release_reply("memberships")

        let devices = app.buttons["Devices"]
        XCTAssertTrue(devices.appears(within: 5))
        XCTAssertFalse(workspaces.exists)
        press(devices)

        let loading = app.otherElements["Loading devices"]
        let invite = app.buttons["Invite device"]
        XCTAssertTrue(loading.appears(within: 5))
        XCTAssertFalse(invite.isEnabled)
        XCTAssertFalse(app.buttons["Edit device"].exists)
        try save(screen, "loading")
        try release_reply("access")

        XCTAssertTrue(app.buttons["edit-phone"].appears(within: 5))
        XCTAssertTrue(loading.disappears(within: 2))
        press(invite)

        let creating = try check_creating_invite()
        try save(screen, "invite_loading")
        try release_reply("create_invite")

        _ = try check_code()
        XCTAssertFalse(creating.exists)
        dismiss_invite()

        press(app.buttons["Back"])
        XCTAssertTrue(devices.appears(within: 5))
        try release_reply("reopening")
        press(devices)

        // The service holds this refresh until we see the previous rows.
        XCTAssertTrue(app.buttons["edit-phone"].appears(within: 5))
        XCTAssertFalse(loading.exists)
        let added = app.buttons["edit-new"]
        XCTAssertFalse(added.exists)
        try release_reply("reopened")
        XCTAssertTrue(added.appears(within: 5))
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

        // Retrying while the previous error is visible should clear it.
        press(approve)
        XCTAssertTrue(approval.disappears(within: 2))
        XCTAssertTrue(app.buttons["edit-MacBook"].appears(within: 5))

        // A second device now requests access. Denying it leaves the first enrolled.
        press(app.buttons["Deny request"])
        let denial = expect_error("Failed to deny request")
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

        try save_verification("verify")

        press(key)
        key.typeText("wrong")
        press(remove)
        XCTAssertTrue(app.staticTexts["The key doesn’t match."].appears(within: 5))
        try save_verification("key_mismatch")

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
        failure.dismiss_toast()
        press(app.buttons["Devices"])
        XCTAssertTrue(app.staticTexts["No devices"].appears(within: 5))
        try save(screen, "empty")
    }

    private func open_devices() {
        #if os(iOS)
        start_after_welcome()
        #endif

        let devices = app.buttons["Devices"]
        XCTAssertTrue(devices.appears(within: 15))
        press(devices)
    }

    private func edit_device(_ button: XCUIElement) {
        press(button)
        XCTAssertTrue(app.textFields["Device name"].appears(within: 5))

        #if os(iOS)
        // XCTest can find the name field while the screen still shows the pencil.
        let admin = app.switches["Admin"]
        XCTAssertTrue(admin.wait(for: \.isHittable, toEqual: true, timeout: 5))
        #endif
    }

    private func check_conflicting_edit() {
        change_access("Admin", on: true)

        let submit = app.buttons["Save changes"]
        press(submit)
        let failure = expect_error("Failed to save changes")
        XCTAssertTrue(submit.exists)

        // Another Admin renames the device before the retry.
        press(submit)
        let conflict = expect_error("Device changed elsewhere")
        XCTAssertFalse(failure.exists)

        #if os(iOS)
        // The replacement must stay tappable after the first toast finishes leaving.
        XCTAssertFalse(conflict.disappears(within: 0.5))
        #endif

        conflict.dismiss_toast()
        XCTAssertTrue(app.buttons["edit-test"].appears(within: 5))
    }

    private func save_verification(_ state: String) throws {
        #if os(iOS)
        // The disabled button can redraw at the next five-second device list refresh.
        try save(screen, state, stable_for: 6)
        #else
        try save(screen, state)
        #endif
    }

    private func remove_last_admin() throws {
        let edit = app.buttons["Edit device"]
        XCTAssertTrue(edit.appears(within: 5))
        edit_device(edit)
        change_access("Admin", on: false)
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

        // Keep the switches in place and hide the old invite while access changes.
        let admin_y = admin_role.frame.midY
        toggle(admin_role)

        let creating = try check_creating_invite()
        XCTAssertEqual(admin_role.frame.midY, admin_y, accuracy: 1)
        try release_reply("change_invite")

        // A failed change restores the original Tool link and QR code.
        let failure = expect_error("Failed to create invite")
        XCTAssertFalse(creating.exists)
        XCTAssertEqual(try check_code(), tool)

        toggle(tool_role)
        let none = try check_code()
        XCTAssertTrue(failure.disappears(within: 2))
        toggle(admin_role)
        let admin = try check_code()
        check_switch(admin_role, on: true)
        check_switch(tool_role, on: false)
        try save(screen, "invite_admin")
        toggle(tool_role)
        let both = try check_code()
        XCTAssertEqual(Set([tool, none, admin, both]).count, 4)
        toggle(tool_role)
        XCTAssertEqual(try check_code(), admin)
        press(app.buttons["Copy link"])
        XCTAssertTrue(app.buttons["Link copied"].appears(within: 3))
        press_settings_shortcut()
        dismiss_invite()
        check_settings_closed()
    }

    private func press_settings_shortcut() {
        #if os(macOS)
        app.typeKey(",", modifierFlags: .command)
        #endif
    }

    // Settings opened behind a sheet appears once that sheet closes.
    private func check_settings_closed() {
        #if os(macOS)
        XCTAssertFalse(app.staticTexts["Open at login"].appears(within: 1))
        #endif
    }

    private func change_access(_ role: String, on: Bool) {
        let control = app.switches[role]
        check_switch(control, on: !on)
        toggle(control)
        check_switch(control, on: on)
    }

    private func toggle(_ control: XCUIElement) {
        #if os(iOS)
        // The named switch spans the row. A quick tap can miss even on the track.
        let track = control.switches.firstMatch
        XCTAssertTrue(track.isHittable || track.wait(for: \.isHittable, toEqual: true, timeout: 2))

        let on = control.value as? String == "1"
        let target = CGVector(dx: on ? 0.2 : 0.8, dy: 0.5)
        track.coordinate(withNormalizedOffset: target).press(forDuration: 0.3)
        #else
        control.short_click()
        #endif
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

    private func check_creating_invite() throws -> XCUIElement {
        let creating = app.otherElements["Creating invite"]
        XCTAssertTrue(creating.appears(within: 5))
        XCTAssertFalse(app.staticTexts["invite-link"].exists)
        XCTAssertFalse(app.buttons["Copy link"].exists)
        XCTAssertNil(try visible_code())
        return creating
    }

    // The isolated service waits for this file before it answers the request.
    private func release_reply(_ name: String) throws {
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let marker = documents.appendingPathComponent("\(name).checked")
        try Data().write(to: marker)
    }

    private func check_code() throws -> String {
        let link = app.staticTexts["invite-link"]
        XCTAssertTrue(link.appears(within: 5))
        #if os(iOS)
        // With large text, the QR code can start below the visible area.
        if !link.isHittable { app.swipeUp() }
        #endif
        let expected = try XCTUnwrap(link.value as? String)
        XCTAssertEqual(try visible_code(), expected)

        return expected
    }

    private func visible_code() throws -> String? {
        let screenshot = XCUIScreen.main.screenshot().pngRepresentation
        let image = try XCTUnwrap(CIImage(data: screenshot))
        let detector = try XCTUnwrap(CIDetector(ofType: CIDetectorTypeQRCode, context: nil))
        let code = detector.features(in: image).first as? CIQRCodeFeature

        return code?.messageString
    }

    private func expect_error(_ label: String) -> XCUIElement {
        let toast = app.buttons[label]
        XCTAssertTrue(toast.appears(within: 5))
        return toast
    }

    private func replace_text(_ field: XCUIElement, with name: String) {
        press(field)

        // A triple tap can select only the last word of a device name.
        field.typeKey("a", modifierFlags: .command)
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
