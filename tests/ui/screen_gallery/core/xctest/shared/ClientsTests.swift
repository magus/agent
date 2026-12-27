import XCTest

@MainActor
final class ClientsTests: ScreenCapture {
    private let screen = "agent/clients"

    func test_clients() throws {
        open_clients()

        let row_list = [
            "Deploy, Pairing · 0916",
            "Build, Last seen 2 minutes ago",
            "Tests, Last seen 1 hour ago",
            "Docs, Unpaired",
        ].map { app.buttons[$0] }
        XCTAssertTrue(row_list[0].appears(within: 5))
        for (row, next) in zip(row_list, row_list.dropFirst()) {
            XCTAssertLessThan(row.frame.midY, next.frame.midY)
        }
        XCTAssertGreaterThanOrEqual(row_list[0].frame.height, 44)
        XCTAssertTrue(app.buttons["New client"].isEnabled)
        try save(screen, "initial")

        #if os(macOS)
        app.typeKey("[", modifierFlags: .command)
        #else
        press(app.buttons["Back"])
        #endif
        XCTAssertTrue(app.buttons["Clients"].appears(within: 5))
    }

    func test_clients_empty() throws {
        open_clients()

        // Without a list to keep, a failed load returns to Workspace.
        let failure = app.buttons["Failed to load clients"]
        XCTAssertTrue(failure.appears(within: 5))
        failure.dismiss_toast()

        press(app.buttons["Clients"])
        XCTAssertTrue(app.staticTexts["No clients"].appears(within: 5))
        XCTAssertTrue(app.buttons["New client"].isEnabled)
        try save(screen, "empty")
    }

    func test_loading() throws {
        open_clients()

        let loading = app.otherElements["Loading clients"]
        XCTAssertTrue(loading.appears(within: 5))
        XCTAssertFalse(app.buttons["New client"].isEnabled)
        try save(screen, "loading")
        try release_reply("clients")

        let docs = app.buttons["Docs, Unpaired"]
        XCTAssertTrue(docs.appears(within: 5))
        XCTAssertTrue(loading.disappears(within: 2))

        press(app.buttons["Back"])
        let clients = app.buttons["Clients"]
        XCTAssertTrue(clients.appears(within: 5))
        try release_reply("clients_reopening")
        press(clients)

        // The service holds this refresh until we see the previous rows.
        XCTAssertTrue(docs.appears(within: 5))
        XCTAssertFalse(loading.exists)
        try release_reply("clients_reopened")

        // A client that starts pairing moves above the ones already paired.
        let pairing = app.buttons["Docs, Pairing · 4821"]
        XCTAssertTrue(pairing.appears(within: 10))
        XCTAssertLessThan(pairing.frame.midY, app.buttons["Build, Last seen 2 minutes ago"].frame.midY)
    }

    private func open_clients() {
        #if os(iOS)
        start_after_welcome()
        #endif

        let clients = app.buttons["Clients"]
        XCTAssertTrue(clients.appears(within: 15))
        press(clients)
    }

    private func press(_ element: XCUIElement) {
        #if os(macOS)
        element.short_click()
        #else
        element.tap()
        #endif
    }
}
