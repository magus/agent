import AppKit

@MainActor
func check_workspace_member(expects_tool_badge: Bool, screenshot: URL) async throws {
    let device = wait_for("Studio Mac") { element in
        labels(element).joined(separator: " ").contains("Studio Mac")
    }

    let device_label = labels(device).joined(separator: " ")
    guard device_label.contains("Connected") else { fail("Expected Studio Mac to be connected") }
    guard device_label.contains("Tool") == expects_tool_badge else { fail("Unexpected Tool badge state") }

    let buttons = windows().flatMap(elements).filter { role($0) == "AXButton" }
    for action in ["Devices", "Clients", "Settings"] {
        guard !buttons.contains(where: { labels($0).contains(action) }) else {
            fail("Unexpected Admin action: \(action)")
        }
    }

    try await capture_screen(to: screenshot)
}
