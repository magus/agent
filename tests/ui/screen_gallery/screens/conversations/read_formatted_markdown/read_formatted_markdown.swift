import XCTest
import Vision

@MainActor
final class MarkdownScreens: ScreenCapture {
    func test_markdown() throws {
        try launch_fixture("markdown")
        let row = app.buttons["Example chat"].firstMatch
        if row.waitForExistence(timeout: 2) && row.isHittable { row.tap() }
        let text = app.descendants(matching: .any).matching(NSPredicate(
            format: "label CONTAINS %@ OR value CONTAINS %@", "Packing list", "Packing list"
        )).firstMatch
        XCTAssertTrue(text.waitForExistence(timeout: 10))
        try save("conversations/read_formatted_markdown", "formatted_reply", showing: text.label)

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
        try save("conversations/read_formatted_markdown", "end_of_json", showing: "Copy JSON")
        app.buttons["Done"].tap()
    }
}
