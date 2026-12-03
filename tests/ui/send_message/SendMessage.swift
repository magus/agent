import XCTest

@MainActor
final class SendMessage: XCTestCase {
    func test_send_without_command_devices() throws {
        continueAfterFailure = false
        let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")
        app.activate()

        let new_conversation = app.buttons["New conversation"].firstMatch
        XCTAssertTrue(new_conversation.waitForExistence(timeout: 15))
        new_conversation.tap()

        let summary = app.staticTexts["Agent can answer, but no devices are set up to run commands."]
        XCTAssertTrue(summary.waitForExistence(timeout: 10))

        let send = app.buttons["Send"]
        XCTAssertFalse(send.isEnabled)
        let composer = app.textFields.firstMatch
        composer.tap()
        composer.typeText("hello test")
        XCTAssertEqual(composer.value as? String, "hello test")
        XCTAssertTrue(send.isEnabled)
        send.tap()

        let sign_in = app.staticTexts["Sign in with ChatGPT first."]
        XCTAssertTrue(sign_in.waitForExistence(timeout: 15))
    }
}
