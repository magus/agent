import XCTest

@MainActor
final class SendMessage: XCTestCase {
    func test_send_without_command_devices() throws {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")
        app.activate()

        let new_conversation = app.buttons["create_first_conversation"]
        XCTAssertTrue(new_conversation.waitForExistence(timeout: 15))
        new_conversation.tap()

        let summary = app.staticTexts["Agent can answer, but no devices are set up to run commands."]
        XCTAssertTrue(summary.waitForExistence(timeout: 10))

        let send = app.buttons["Send"]
        XCTAssertFalse(send.isEnabled)
        let composer = app.textFields.firstMatch
        composer.tap()
        composer.typeText("hello test")
        let draft = XCTNSPredicateExpectation(
            predicate: NSPredicate(format: "value == %@", "hello test"),
            object: composer
        )
        XCTAssertEqual(XCTWaiter.wait(for: [draft], timeout: 10), .completed,
                       "Composer contains " + String(describing: composer.value))
        XCTAssertTrue(send.isEnabled)
        send.tap()

        let sign_in = app.staticTexts["Sign in with ChatGPT first."]
        XCTAssertTrue(sign_in.waitForExistence(timeout: 15))
    }
}
