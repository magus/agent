import AppKit
import ApplicationServices

@MainActor
extension UIDriver {
    static func startup_error() {
        _ = wait_for("Agent couldn’t start") { labels($0).contains("Agent couldn’t start") }
        _ = wait_for("Try Again") { labels($0).contains("Try Again") }
        let diagnostic = windows().flatMap(elements).flatMap(labels)
        guard !diagnostic.contains(where: { $0.contains("couldn’t be saved") || $0.contains("Not a directory") || $0.contains("os error") }) else {
            fail("A startup diagnostic appeared in the window")
        }
    }
}
