import XCTest

@MainActor
final class SettingsTests: ScreenCapture {
    func test_settings() throws {
        start_after_welcome()
        let welcome = app.buttons["Create workspace"]
        XCTAssertTrue(welcome.appears(within: 10))
        app.menuBars.menuBarItems["Agent"].click()
        app.menuItems["Settings…"].click()

        let settings = app.sheets.firstMatch
        XCTAssertTrue(settings.appears(within: 5), app.debugDescription)
        XCTAssertTrue(settings.staticTexts["Settings"].exists)
        XCTAssertTrue(settings.staticTexts["Open at login"].exists)

        let login = settings.switches.firstMatch
        XCTAssertTrue(login.appears(within: 3), settings.debugDescription)
        XCTAssertTrue(settings.staticTexts["Computer Use"].exists)

        let accessibility = settings.buttons["Accessibility"]
        let recording = settings.buttons["Screen Recording"]
        let allowed = NSPredicate(format: "value == %@", "Allowed")
        for row in [accessibility, recording] where row.value as? String != "Allowed" {
            let permission = XCTNSPredicateExpectation(predicate: allowed, object: row)
            wait(for: [permission], timeout: 5)
        }

        XCTAssertEqual(login.value as? Int, 0)
        try save("agent/settings", "initial")

        login.short_click()
        XCTAssertEqual(login.value as? Int, 1, app.debugDescription)
        try save("agent/settings", "open_at_login")

        app.typeKey(.escape, modifierFlags: [])
        XCTAssertTrue(settings.disappears(within: 3))
        XCTAssertTrue(welcome.exists)

        app.typeKey(",", modifierFlags: .command)
        XCTAssertTrue(settings.appears(within: 3))
        XCTAssertEqual(login.value as? Int, 1)

        login.short_click()
        XCTAssertEqual(login.value as? Int, 0)

        check_privacy_panes(accessibility: accessibility, recording: recording)
        settings.buttons["Close"].short_click()
        XCTAssertTrue(settings.disappears(within: 3))

        welcome.short_click()
        let copy = app.buttons["Copy secret key"]
        XCTAssertTrue(copy.appears(within: 5))
        let key = app.staticTexts["workspace-secret-key"]
        let original = try XCTUnwrap(key.value as? String)

        app.typeKey(",", modifierFlags: .command)
        XCTAssertTrue(settings.appears(within: 3))
        let outside = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.1, dy: 0.5))
        outside.click()
        XCTAssertTrue(settings.disappears(within: 3))
        XCTAssertEqual(key.value as? String, original)

        app.menuBars.menuBarItems["Agent"].click()
        app.menuItems["About Agent"].click()
        let label = #"Version \d+\.\d+\.\d+ · \d{4}-\d\d-\d\d \d\d:\d\d · [0-9a-f]{7,}(-dirty)?"#
        let build = NSPredicate(format: "value MATCHES %@", label)
        XCTAssertTrue(app.staticTexts.matching(build).firstMatch.appears(within: 5), app.debugDescription)
    }

    private func check_privacy_panes(accessibility: XCUIElement, recording: XCUIElement) {
        let system = XCUIApplication(bundleIdentifier: "com.apple.systempreferences")
        let pane_list = [
            (accessibility, "Accessibility"),
            (recording, "Screen & System Audio Recording"),
        ]
        for (row, title) in pane_list {
            row.short_click()
            XCTAssertTrue(system.wait(for: .runningForeground, timeout: 8))
            XCTAssertTrue(system.windows[title].appears(within: 20), system.windows.firstMatch.title)
            app.activate()
            XCTAssertTrue(app.sheets.firstMatch.appears(within: 3))
        }
    }
}
