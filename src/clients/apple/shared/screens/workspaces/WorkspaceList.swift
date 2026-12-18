import Foundation

struct WorkspaceList: Decodable {
    let memberships: [WorkspaceMembership]
    let pending_requests: [Request]?

    var waiting: [Request] { pending_requests ?? [] }
    var is_empty: Bool { memberships.isEmpty && waiting.isEmpty }

    @MainActor
    static func load() async -> Self? {
        await workspace_request(["action": "workspace_memberships"])
    }

    struct Request: Decodable, Identifiable {
        let id: String
        let workspace_id: String
        let name: String
        let expires_at: TimeInterval

        @MainActor
        func cancel() async -> Bool {
            struct Reply: Decodable {}
            let reply: Reply? = await workspace_request([
                "action": "cancel_link",
                "workspace_id": workspace_id,
                "request_id": id,
            ])
            return reply != nil
        }
    }
}
