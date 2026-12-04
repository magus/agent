import XCTest

extension ConversationScreens {
    func conversation_json() throws {
        settings("View conversation JSON…")
        let web = app.webViews.firstMatch
        XCTAssertTrue(web.waitForExistence(timeout: 10))
        try save("conversations/conversation_json", "saved_entries", showing: "Copy JSON")
        app.buttons["OpenAI events"].tap()
        try save("conversations/conversation_json", "empty_event_list", showing: "No OpenAI events were captured. Earlier turns are available under Saved conversation.")
        app.buttons["Done"].tap()
    }
}
