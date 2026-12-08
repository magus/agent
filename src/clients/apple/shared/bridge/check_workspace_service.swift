@MainActor
func check_workspace_service() async -> Bool {
    let reply: Memberships? = await workspace_request(["action": "workspace_memberships"])
    return reply != nil
}

private struct Memberships: Decodable {
    let workspace_list: [String]
}
