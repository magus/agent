import AppKit
import XCTest

@MainActor
final class WelcomeTests: ScreenCapture {
    func test_welcome() throws {
        XCTAssertTrue(app.staticTexts["Service unavailable"].waitForExistence(timeout: 10))
        try save("agent/welcome", "startup_error")

        app.buttons["Retry"].click()
        assert_welcome()
        try save("agent/welcome", "initial")
    }

    func test_legacy_link() throws {
        let retired = try XCTUnwrap(URL(string: "agent-workspace://link/old"))
        XCTAssertNil(NSWorkspace.shared.urlForApplication(toOpen: retired))

        assert_welcome()
        XCTAssertFalse(app.sheets.firstMatch.exists)
    }

    private func assert_welcome() {
        XCTAssertTrue(app.buttons["Create workspace"].waitForExistence(timeout: 10))
        XCTAssertEqual(app.windows.count, 1)
        XCTAssertTrue(app.windows["Agent"].exists)
        XCTAssertFalse(app.buttons["Retry"].exists)

        for title in ["Create workspace", "Join workspace"] {
            XCTAssertTrue(app.buttons[title].isEnabled)
        }
    }
}
