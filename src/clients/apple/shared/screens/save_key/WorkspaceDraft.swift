import Foundation

struct WorkspaceDraft: Hashable {
    let workspace_id = UUID().uuidString.lowercased()
    private let key = SecretKey()
    var secret_key: String { key.value }

    @MainActor
    func create() async -> Bool {
        let reply: CreatedWorkspace? = await workspace_request([
            "action": "create_workspace",
            "workspace_id": workspace_id,
            "recovery_verifier": key.verifier,
        ])

        return reply?.workspace_id == workspace_id
    }

    private struct CreatedWorkspace: Decodable {
        let workspace_id: String
    }
}
