import AppKit

@MainActor
func workspace_role_none(in gallery: URL) async throws {
    let screenshot = gallery.appendingPathComponent("agent/workspace/workspace_role_none/macos.png")
    try await check_workspace_member(expects_tool_badge: false, screenshot: screenshot)
}
