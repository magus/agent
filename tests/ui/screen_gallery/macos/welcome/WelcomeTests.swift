import AppKit
import XCTest

@MainActor
final class WelcomeTests: ScreenCapture {
    func test_welcome() throws {
        // Neither Escape nor a click should reveal the choices early.
        app.typeKey(.escape, modifierFlags: [])
        let center = app.windows.firstMatch.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5))
        center.click()
        XCTAssertFalse(app.buttons["Create workspace"].appears(within: 1))
        XCTAssertFalse(app.buttons["Join workspace"].exists)

        assert_welcome()
        let error = app.buttons["Service unavailable"]
        XCTAssertFalse(error.exists)
        try save("agent/welcome", "initial")

        app.buttons["Create workspace"].short_click()
        XCTAssertTrue(error.appears(within: 5))
        assert_welcome()

        app.buttons["Join workspace"].short_click()
        XCTAssertTrue(app.sheets.firstMatch.appears(within: 5))
        XCTAssertFalse(error.exists)
    }

    func test_legacy_link() throws {
        let retired = try XCTUnwrap(URL(string: "agent-workspace://link/old"))
        XCTAssertNil(NSWorkspace.shared.urlForApplication(toOpen: retired))

        XCTAssertFalse(app.sheets.firstMatch.exists)
        XCTAssertFalse(app.buttons["Create workspace"].exists)
        assert_welcome()
    }

    private func assert_welcome() {
        XCTAssertTrue(app.buttons["Create workspace"].appears(within: 10))
        XCTAssertEqual(app.windows.count, 1)
        XCTAssertTrue(app.windows["Agent"].exists)
        XCTAssertFalse(app.buttons["Retry"].exists)

        for title in ["Create workspace", "Join workspace"] {
            XCTAssertTrue(app.buttons[title].isEnabled)
        }
    }
}
