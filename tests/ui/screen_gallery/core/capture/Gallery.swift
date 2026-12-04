import XCTest

@MainActor
final class WorkspaceScreens: SavedChatScreens {
    func test_workspace() throws {
        try review_request()
        try replace_key()
        try link_workspace()
        try request_access()
        try save_key()
    }

    func test_linked_devices() throws { try linked_devices() }
    func test_devices() throws { try paired_devices() }
    func test_chatgpt() throws { try sign_out() }
}

@MainActor
final class ConversationScreens: SavedChatScreens {
    func test_conversation() throws {
        try browse_conversations()
        try inspect_tool_result()
        try create_conversation()
    }

    func test_conversation_settings() throws { try conversation_defaults() }
    func test_conversation_json() throws { try conversation_json() }
}
