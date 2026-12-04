import AppKit
import ApplicationServices

@MainActor
extension UIDriver {
    static func isolated(visible_reply: String, hidden_reply: String) {
        // Read each chat as a user would, with its window in front of the other instance.
        _ = wait_for("conversation window") { role($0) == "AXWindow" }
        let result = AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
        check(result, "bring the conversation app forward")

        visible(visible_reply)
        guard !windows().flatMap(elements).flatMap(labels).contains(hidden_reply) else {
            fail("A conversation from the other app instance appeared")
        }
    }

    static func find() {
        visible("Example chat")
        let window = windows().first!
        let close = attribute(window, kAXCloseButtonAttribute) as! AXUIElement
        check(AXUIElementPerformAction(close, kAXPressAction as CFString), "close chat")
        menu("Find…")
        _ = wait_for("focused search field") { element in
            role(element) == "AXTextField" && labels(element).contains("Search titles") && attribute(element, kAXFocusedAttribute) as? Bool == true
        }
        let text = Array("reviewcheck".utf16)
        for down in [true, false] {
            let event = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: down)!
            event.keyboardSetUnicodeString(stringLength: text.count, unicodeString: text)
            event.postToPid(pid)
        }
        visible("reviewcheck")
    }

    static func long_history() async throws {
        let deadline = Date().addingTimeInterval(15)
        var found = false
        repeat {
            let tree = windows().flatMap(elements)
            let web_areas = tree.filter { role($0) == "AXWebArea" }
            guard web_areas.count < 16 else { fail("Created \(web_areas.count) renderers while opening long history") }
            found = web_areas.contains { area in
                guard let window = attribute(area, kAXWindowAttribute),
                      let area_frame = frame(area),
                      let window_frame = frame(window as! AXUIElement),
                      area_frame.intersects(window_frame) else { return false }
                return elements(area).contains { labels($0).contains("Latest fixture reply") }
            }
            if found { break }
            try await Task.sleep(for: .milliseconds(30))
        } while Date() < deadline
        guard found else { fail("Latest reply did not appear in a web view") }
    }
}
