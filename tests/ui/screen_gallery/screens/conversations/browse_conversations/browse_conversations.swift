import XCTest

extension ConversationScreens {
    func browse_conversations() throws {
        try save("conversations/browse_conversations", "saved_chat", showing: "The notes are ready.")
        app.navigationBars.buttons.element(boundBy: 0).tap()
        try save("conversations/browse_conversations", "chat_list", showing: "Example chat")
    }

    func create_conversation() throws {
        app.buttons["Example chat"].firstMatch.tap()
        app.buttons["New conversation"].firstMatch.tap()
        try save("conversations/browse_conversations", "chat_creation_failed", showing: "Couldn’t create the conversation.")
    }
}
