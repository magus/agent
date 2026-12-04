import AppKit
import ApplicationServices

@MainActor
extension UIDriver {
    static func switch_service(workspace: String) {
        visible("Example chat")
        menu("Conversation JSON")
        window_count("Conversation JSON", 1)
        row("Second chat")
        visible("Second chat reply")
        menu("Conversation JSON")
        window_count("Conversation JSON", 2)
        menu("Workspace…")
        press(workspace)
        window_count("Conversation JSON", 0)
        visible("Second chat reply")
    }

    static func connection_error(workspace: String) {
        visible("Example chat")
        menu("Workspace…")
        press(workspace)
        visible("Service fixture is offline")
    }
}
