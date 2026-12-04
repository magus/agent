import XCTest

extension ConversationScreens {
    func inspect_tool_result() throws {
        app.buttons["Second chat"].firstMatch.tap()
        app.buttons["Capture, Mac mini, completed"].firstMatch.tap()
        try save("conversations/inspect_a_tool_result", "expanded_tool_result", showing: "Open screenshot")
        app.buttons["Open screenshot"].tap()
        try save("conversations/inspect_a_tool_result", "screenshot_preview", showing: "Done")
        app.buttons["Done"].tap()
        app.navigationBars.buttons.element(boundBy: 0).tap()
    }
}
