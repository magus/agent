import XCTest

extension WorkspaceScreens {
    @MainActor
    func linked_devices() throws {
        settings("Workspace…")
        try linked("device_access")
        app.buttons["Back"].tap()
        app.buttons["Workspace ba96300a"].tap()
        XCTAssertTrue(app.buttons["Close"].firstMatch.waitForNonExistence(timeout: 10))
        XCTAssertTrue(app.staticTexts["Second chat reply"].firstMatch.waitForExistence(timeout: 15))
        settings("Workspace…")
        try linked("last_admin")
        app.buttons["Remove Admin access…"].firstMatch.tap()
        try save("workspace/linked_devices", "remove_last_admin", showing: "Remove access")

    }

    @MainActor
    private func linked(_ state: String) throws {
        app.buttons["Linked devices"].tap()
        let tools = app.buttons["Remove Tool access…"].firstMatch
        if state == "device_access" {
            XCTAssertTrue(tools.waitForExistence(timeout: 5))
        } else {
            XCTAssertTrue(tools.waitForNonExistence(timeout: 5))
        }
        try save("workspace/linked_devices", state, showing: "Remove Admin access…")
    }
}
