import XCTest
import Vision

@MainActor
class ScreenCapture: XCTestCase {
    let app = XCUIApplication(bundleIdentifier: "com.iamnoah.agent")

    override func setUpWithError() throws {
        continueAfterFailure = false
        app.activate()
    }

    func save(_ screen: String, _ state: String, showing title: String) throws {
        let visible = app.descendants(matching: .any).matching(NSPredicate(format: "label == %@ OR value == %@", title, title)).firstMatch
        XCTAssertTrue(visible.exists || visible.waitForExistence(timeout: 10), "Missing " + title + "\n" + app.debugDescription)
        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let group = docs.appendingPathComponent("gallery/" + screen)
        try FileManager.default.createDirectory(at: group, withIntermediateDirectories: true)
        let path = group.appendingPathComponent(state + ".png")
        // A sheet can enter the accessibility tree while it is still sliding into place.
        var screenshot = XCUIScreen.main.screenshot()
        var settled = false
        for _ in 0..<12 {
            Thread.sleep(forTimeInterval: 0.25)
            let next = XCUIScreen.main.screenshot()
            settled = next.pngRepresentation == screenshot.pngRepresentation
            screenshot = next
            if settled { break }
        }
        XCTAssertTrue(settled, "The screen kept changing: " + screen + "/" + state)
        let display = try XCTUnwrap(screenshot.image.cgImage)
        XCTAssertEqual(display.width, 1170, "Expected the full iPhone 17e display")
        XCTAssertEqual(display.height, 2532, "Expected the full iPhone 17e display")
        if state == "save_key" {
            let key = app.staticTexts.matching(NSPredicate(format: "label MATCHES %@", "[0-9A-F-]{72}")).firstMatch
            XCTAssertTrue(key.exists)
            let image = screenshot.image
            let format = UIGraphicsImageRendererFormat()
            format.scale = image.scale
            let redacted = UIGraphicsImageRenderer(size: image.size, format: format).pngData { context in
                image.draw(at: .zero)
                context.cgContext.setFillColor(UIColor.gray.cgColor)
                var row = key.frame
                row.size.width = app.frame.width - 2 * row.minX
                context.cgContext.fill(row.integral)
            }
            try redacted.write(to: path)
        } else {
            try screenshot.pngRepresentation.write(to: path)
        }
    }

}

@MainActor
final class ComposerScreens: ScreenCapture {
    func test_draft() throws {
        let summary = app.staticTexts["Agent can answer, but no devices are set up to run commands."]
        if !summary.waitForExistence(timeout: 5) {
            app.buttons["Example chat"].firstMatch.tap()
        }
        XCTAssertTrue(summary.waitForExistence(timeout: 10))
        let composer = app.textFields.firstMatch
        composer.tap()
        composer.typeText("hello test")
        XCTAssertEqual(composer.value as? String, "hello test")
        XCTAssertTrue(app.buttons["Send"].isEnabled)
        try save("composer", "draft", showing: "hello test")
    }
}

@MainActor
final class LaunchScreens: ScreenCapture {
    func test_onboarding() throws {
        try save("onboarding", "first_launch", showing: "Create workspace")
    }

    func test_startup() throws {
        try save("startup", "error", showing: "Try Again")
    }
}

@MainActor
final class Gallery: ScreenCapture {
    override func setUpWithError() throws {
        continueAfterFailure = false
        let endpoint = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_GALLERY_ENDPOINT"])
        // Each method starts in the fixture's saved chat, including methods run on their own.
        app.terminate()
        let home = URL(fileURLWithPath: endpoint).deletingLastPathComponent()
        let selection = home.appendingPathComponent("Library/Application Support/Agent/client/selection.json")
        let original = try Data(contentsOf: home.appendingPathComponent("gallery-selection.json"))
        try original.write(to: selection, options: .atomic)
        app.launchEnvironment["AGENT_LOCAL_WORKSPACE_SERVICE"] = endpoint
        app.launch()
        let message = app.staticTexts["The notes are ready."].firstMatch
        let row = app.buttons["Example chat"].firstMatch
        let ready = XCTNSPredicateExpectation(predicate: NSPredicate { _, _ in
            message.exists || (row.exists && row.isHittable)
        }, object: nil)
        XCTAssertEqual(XCTWaiter.wait(for: [ready], timeout: 15), .completed)
        if !message.exists { row.tap() }
        XCTAssertTrue(message.waitForExistence(timeout: 10))
    }

    func test_linked_devices() throws { try linked_devices() }
    func settings(_ item: String) {
        let button = app.buttons["Settings"].firstMatch
        XCTAssertTrue(button.exists || button.waitForExistence(timeout: 15))
        button.tap()
        app.buttons[item].tap()
    }

    func test_workspace() throws {
        settings("Workspace…")
        try save("workspace", "admin_review", showing: "Approve")
        app.buttons["Replace secret key"].tap()
        try save("workspace", "replace_key", showing: "The old key will stop working. Linked devices keep their access.")
        app.buttons["Back"].tap()
        app.buttons["Link workspace"].tap()
        try save("workspace", "link", showing: "Request access")
        app.buttons["Use a secret key"].tap()
        try save("workspace", "secret_key", showing: "Link device")
        app.buttons["Back"].tap()
        app.buttons["Back"].tap()
        app.buttons["Close"].tap()

        invite("ef175a56-5408-4566-869f-fed8342ce422")
        try save("workspace", "already_linked", showing: "This device is already linked.")
        app.buttons["Close"].tap()
        invite("a9f8044d-10eb-408e-b34f-ebddc482ff01")
        try save("workspace", "invite", showing: "Request access")
        app.buttons["Request access"].tap()
        try save("workspace", "waiting", showing: "Waiting for approval")
        app.buttons["Cancel request"].tap()
        app.buttons["Close"].tap()
        invite("a9f8044d-10eb-408e-b34f-ebddc482ff02")
        app.buttons["Request access"].tap()
        try save("workspace", "denied", showing: "An admin denied this request.")
        app.buttons["Back"].tap()
        app.buttons["Close"].tap()

        invite("a9f8044d-10eb-408e-b34f-ebddc482ff03")
        app.buttons["Request access"].tap()
        XCTAssertTrue(app.buttons["Settings"].firstMatch.waitForExistence(timeout: 10))
        try save("workspace", "approved", showing: "No conversations yet")
        XCTAssertFalse(app.staticTexts["Wrong workspace"].exists)
        settings("Workspace…")
        app.buttons["Create workspace"].tap()
        try save("workspace", "save_key", showing: "I saved my key")
    }

    private func invite(_ id: String) {
        XCUIDevice.shared.system.open(URL(string: "agent-workspace://link/" + id)!)
    }

    func test_conversation() throws {
        try save("conversation", "saved", showing: "The notes are ready.")
        app.navigationBars.buttons.element(boundBy: 0).tap()
        try save("conversation", "list", showing: "Example chat")
        app.buttons["Second chat"].firstMatch.tap()
        app.buttons["Capture, Mac mini, completed"].firstMatch.tap()
        try save("conversation", "tool_result", showing: "Open screenshot")
        app.buttons["Open screenshot"].tap()
        try save("conversation", "screenshot", showing: "Done")
        app.buttons["Done"].tap()
        app.navigationBars.buttons.element(boundBy: 0).tap()
        app.buttons["Example chat"].firstMatch.tap()
        app.buttons["New conversation"].firstMatch.tap()
        try save("conversation", "error", showing: "Couldn’t create the conversation.")
    }

    func test_conversation_settings() throws {
        settings("Conversation settings…")
        try save("conversation_settings", "defaults", showing: "Save")
        app.buttons["Cancel"].tap()
    }

    func test_devices() throws {
        settings("Devices…")
        try save("devices", "paired", showing: "Office Mac")
        app.buttons["Pair manually"].tap()
        try save("devices", "manual", showing: "Request connection")
        app.buttons["Pair manually"].tap()
        app.buttons["Rename Office Mac"].tap()
        try save("devices", "rename", showing: "Device name")
        app.buttons["Cancel"].tap()
        app.buttons["Options for Office Mac"].tap()
        app.buttons["Revoke its access"].tap()
        try save("devices", "revoke", showing: "Revoke access")
    }

    func test_chatgpt() throws {
        settings("ChatGPT account…")
        try save("chatgpt", "signed_out", showing: "Continue with ChatGPT")
        app.buttons["Done"].tap()
        settings("Workspace ba96300a")
        // The signed-in workspace supplies model options when it finishes connecting.
        let selected_model = NSPredicate(format: "label == %@ AND value == %@", "Model", "gpt-5")
        XCTAssertTrue(app.buttons.matching(selected_model).firstMatch.waitForExistence(timeout: 15))
        app.terminate()
        app.launch()
        XCTAssertTrue(app.staticTexts["Second chat reply"].firstMatch.waitForExistence(timeout: 15))
        settings("ChatGPT account…")
        try save("chatgpt", "signed_in", showing: "Signed in as, studio@example.test")
        app.buttons["Sign out"].tap()
        try save("chatgpt", "sign_out_confirmation", showing: "Sign this workspace out of ChatGPT?")
    }

    func test_conversation_json() throws {
        settings("View conversation JSON…")
        let web = app.webViews.firstMatch
        XCTAssertTrue(web.waitForExistence(timeout: 10))
        try save("conversation_json", "saved", showing: "Copy JSON")
        app.buttons["OpenAI events"].tap()
        try save("conversation_json", "empty_events", showing: "No OpenAI events were captured. Earlier turns are available under Saved conversation.")
        app.buttons["Done"].tap()
    }
}

@MainActor
final class MarkdownScreens: ScreenCapture {
    func test_markdown() throws {
        let row = app.buttons["Example chat"].firstMatch
        if row.waitForExistence(timeout: 2) && row.isHittable { row.tap() }
        let text = app.descendants(matching: .any).matching(NSPredicate(
            format: "label CONTAINS %@ OR value CONTAINS %@", "Packing list", "Packing list"
        )).firstMatch
        XCTAssertTrue(text.waitForExistence(timeout: 10))
        try save("markdown", "formatting", showing: text.label)

        app.buttons["Settings"].firstMatch.tap()
        app.buttons["View conversation JSON…"].tap()
        let web = app.webViews.firstMatch
        XCTAssertTrue(web.waitForExistence(timeout: 10))

        var reached_end = false
        for _ in 0..<8 {
            web.swipeLeft()
            let request = VNRecognizeTextRequest()
            try VNImageRequestHandler(data: web.screenshot().pngRepresentation).perform([request])
            let lines = request.results?.compactMap { $0.topCandidates(1).first?.string } ?? []
            reached_end = lines.contains { $0.contains("COMPASS") }
            if reached_end { break }
        }
        XCTAssertTrue(reached_end, "The last word should be visible")

        // The last word can appear before the scroll view reaches its right edge.
        web.swipeLeft()
        // Let the edge bounce and scroll indicator finish before comparing pixels.
        Thread.sleep(forTimeInterval: 1.5)
        try save("markdown", "json_end", showing: "Copy JSON")
        app.buttons["Done"].tap()
    }
}
