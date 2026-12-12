import AppKit

@MainActor
func workspace_role_tool(in gallery: URL) async throws {
    let screenshot = gallery.appendingPathComponent("agent/workspace/workspace_role_tool/macos.png")
    try await check_workspace_member(expects_tool_badge: true, screenshot: screenshot)
}
