import XCTest

@MainActor
final class ComposerScreens: ScreenCapture {
    func test_draft() throws {
        try launch_fixture("composer")
        let summary = app.staticTexts["Agent can answer, but no devices are set up to run commands."]
        if !summary.waitForExistence(timeout: 5) {
            app.buttons["Example chat"].firstMatch.tap()
        }
        XCTAssertTrue(summary.waitForExistence(timeout: 10))
        let composer = app.textFields.firstMatch
        composer.tap()
        composer.typeText("hello test")
        let draft = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "value == %@", "hello test"),
            object: composer
        )
        XCTAssertEqual(XCTWaiter.wait(for: [draft], timeout: 10), .completed,
                       "Composer contains " + String(describing: composer.value))
        XCTAssertTrue(app.buttons["Send"].isEnabled)
        try save("conversations/write_a_message", "message_draft", showing: "hello test")
    }
}
