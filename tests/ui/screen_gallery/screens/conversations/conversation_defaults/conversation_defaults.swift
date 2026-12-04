import XCTest

extension ConversationScreens {
    func conversation_defaults() throws {
        settings("Conversation settings…")
        try save("conversations/conversation_defaults", "new_chat_defaults", showing: "Save")
        app.buttons["Cancel"].tap()
    }
}
