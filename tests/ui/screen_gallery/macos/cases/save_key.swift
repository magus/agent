import AppKit
import ApplicationServices

@MainActor
func save_key(in gallery: URL) async throws {
    let directory = gallery.appendingPathComponent("agent/save_key")

    func press(_ title: String) {
        let button = wait_for(title) { role($0) == "AXButton" && labels($0).contains(title) }
        check(AXUIElementPerformAction(button, kAXPressAction as CFString), "press " + title)
    }

    func key() -> AXUIElement {
        wait_for("secret key value") {
            attribute($0, kAXIdentifierAttribute) as? String == "workspace-secret-key"
        }
    }

    func capture(_ state: String, with_key: Bool = true) async throws {
        let path = directory.appendingPathComponent(state)
        try await capture_screen(to: path.appendingPathComponent("macos.png"))
        if with_key {
            let window = frame(windows()[0])!
            let text = frame(key())!.offsetBy(dx: -window.minX, dy: -window.minY)
            let bounds = [text.minX, text.minY, text.width, text.height].map { $0 * 2 }
            try JSONEncoder().encode(bounds).write(to: path.appendingPathComponent("macos.key.json"))
        }
    }

    press("Create workspace")
    press("Copy secret key")
    guard let discarded = NSPasteboard.general.string(forType: .string), discarded.count == 22 else {
        fail("Expected a full recovery key on the clipboard")
    }
    press("Back")
    press("Create workspace")
    let confirm = wait_for("confirmation button") { labels($0).contains("I saved my key") && role($0) == "AXButton" }
    guard attribute(confirm, kAXEnabledAttribute) as? Bool == false else {
        fail("Confirmation should start disabled for a new key")
    }
    _ = wait_for("confirmation to enable") {
        role($0) == "AXButton" && labels($0).contains("I saved my key") && attribute($0, kAXEnabledAttribute) as? Bool == true
    }
    try await capture("initial")
    press("Copy secret key")
    guard let saved = NSPasteboard.general.string(forType: .string), saved != discarded,
          saved.count == 22, labels(key()).contains(saved) else {
        fail("Copy must match the new draft")
    }
    _ = wait_for("copied") { labels($0).contains("Secret key copied") }
    _ = wait_for("Copy to return") { labels($0).contains("Copy secret key") }

    press("I saved my key")
    _ = wait_for("ready to create") { role($0) == "AXButton" && labels($0).contains("Create workspace") }
    try await capture("ready")
    press("Create workspace")
    _ = wait_for("creation failure toast") { labels($0).contains("Failed to create workspace") }
    guard labels(key()).contains(saved) else { fail("Retry changed the key") }
    try await capture("failed")
    press("Create workspace")
    _ = wait_for("confirmation") { labels($0).contains("Workspace created") }
    try await capture("created", with_key: false)

    _ = wait_for("confirmation to dismiss") { element in
        role(element) == "AXWindow" && !elements(element).contains { labels($0).contains("Workspace created") }
    }
    try await capture_screen(to: gallery.appendingPathComponent("agent/workspace/workspace_role_admin/macos.png"))
}
