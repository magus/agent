import XCTest

extension Gallery {
    @MainActor
    func linked_devices() throws {
        settings("Workspace…")
        try linked("mixed_access")
        app.buttons["Back"].tap()
        app.buttons["Workspace ba96300a"].tap()
        XCTAssertTrue(app.buttons["Close"].firstMatch.waitForNonExistence(timeout: 10))
        XCTAssertTrue(app.staticTexts["Second chat reply"].firstMatch.waitForExistence(timeout: 15))
        settings("Workspace…")
        try linked("this_device")
        app.buttons["Remove Admin access…"].firstMatch.tap()
        try save("linked_devices", "remove_last_admin", showing: "Remove access")

    }

    @MainActor
    private func linked(_ state: String) throws {
        app.buttons["Linked devices"].tap()
        let tools = app.buttons["Remove Tool access…"].firstMatch
        if state == "mixed_access" {
            XCTAssertTrue(tools.waitForExistence(timeout: 5))
        } else {
            XCTAssertTrue(tools.waitForNonExistence(timeout: 5))
        }
        try save("linked_devices", state, showing: "Remove Admin access…")
    }
}
