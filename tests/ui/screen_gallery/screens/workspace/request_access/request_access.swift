import XCTest

extension WorkspaceScreens {
    func request_access() throws {
        invite("ef175a56-5408-4566-869f-fed8342ce422")
        try save("workspace/request_access", "already_linked", showing: "This device is already linked.")
        app.buttons["Close"].tap()
        invite("a9f8044d-10eb-408e-b34f-ebddc482ff01")
        try save("workspace/request_access", "new_invitation", showing: "Request access")
        app.buttons["Request access"].tap()
        try save("workspace/request_access", "waiting_for_approval", showing: "Waiting for approval")
        app.buttons["Cancel request"].tap()
        app.buttons["Close"].tap()
        invite("a9f8044d-10eb-408e-b34f-ebddc482ff02")
        app.buttons["Request access"].tap()
        try save("workspace/request_access", "access_denied", showing: "An admin denied this request.")
        app.buttons["Back"].tap()
        app.buttons["Close"].tap()

        invite("a9f8044d-10eb-408e-b34f-ebddc482ff03")
        app.buttons["Request access"].tap()
        XCTAssertTrue(app.buttons["Settings"].firstMatch.waitForExistence(timeout: 10))
        try save("workspace/request_access", "access_approved", showing: "No conversations yet")
        XCTAssertFalse(app.staticTexts["Wrong workspace"].exists)
    }

    private func invite(_ id: String) {
        XCUIDevice.shared.system.open(URL(string: "agent-workspace://link/" + id)!)
    }
}
