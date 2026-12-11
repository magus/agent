import Foundation

struct WorkspaceMembership: Decodable, Identifiable {
    let id: String
    let name: String
    let admin: Bool
    let tool: Bool
    let device_name: String

    @MainActor
    static func load() async -> [Self]? {
        let reply: MembershipReply? = await workspace_request(["action": "workspace_memberships"])
        return reply?.memberships
    }

    private struct MembershipReply: Decodable {
        let memberships: [WorkspaceMembership]
    }
}
