import XCTest

extension WorkspaceScreens {
    func sign_out() throws {
        settings("ChatGPT account…")
        try save("chatgpt/sign_out", "signed_out", showing: "Continue with ChatGPT")
        app.buttons["Done"].tap()
        settings("Workspace ba96300a")
        // The signed-in workspace supplies model options when it finishes connecting.
        let selected_model = NSPredicate(format: "label == %@ AND value == %@", "Model", "gpt-5")
        XCTAssertTrue(app.buttons.matching(selected_model).firstMatch.waitForExistence(timeout: 15))
        app.terminate()
        app.launch()
        XCTAssertTrue(app.staticTexts["Second chat reply"].firstMatch.waitForExistence(timeout: 15))
        settings("ChatGPT account…")
        try save("chatgpt/sign_out", "signed_in", showing: "Signed in as, studio@example.test")
        app.buttons["Sign out"].tap()
        try save("chatgpt/sign_out", "confirm_sign_out", showing: "Sign this workspace out of ChatGPT?")
    }
}
