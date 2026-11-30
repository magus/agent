import XCTest

final class Layout: XCTestCase {
    @MainActor
    func testConversationJSON() async throws {
        let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")
        app.activate()
        let settings = app.buttons["Settings"].firstMatch
        XCTAssertTrue(settings.waitForExistence(timeout: 15))
        settings.tap()
        app.buttons["View conversation JSON…"].tap()
        let web = app.webViews.firstMatch
        XCTAssertTrue(web.waitForExistence(timeout: 10))
        let marker = web.descendants(matching: .any).matching(NSPredicate(
            format: "label CONTAINS %@ OR value CONTAINS %@", "END_MARKER", "END_MARKER"
        )).firstMatch
        XCTAssertTrue(marker.waitForExistence(timeout: 10))
        web.swipeLeft()

        let bundle = Bundle(for: Self.self)
        let page = try XCTUnwrap(bundle.url(forResource: "index", withExtension: "html", subdirectory: "markdown"))
        let script = try XCTUnwrap(bundle.url(forResource: "layout", withExtension: "js"))
        try await checkRendererLayout(page: page, script: script)
    }
}
