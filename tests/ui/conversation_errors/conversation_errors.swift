import AppKit
import ApplicationServices

@MainActor
extension UIDriver {
    static func stop() {
        visible("First reply")
        menu("Stop Response")
    }

    static func workspace_closed(reply: String) {
        visible(reply)
        guard !windows().flatMap(elements).flatMap(labels).contains("Workspace ID") else { fail("Workspace sheet remained open") }
    }

    static func read_without_error(reply: String) {
        visible(reply)
        guard !windows().flatMap(elements).flatMap(labels).contains("Couldn’t stop the response.") else {
            fail("Another conversation's error appeared")
        }
    }

    static func chat_error(message: String) {
        visible("Example chat")
        menu("New Conversation")
        banner(message)
    }
}
