import CryptoKit
import Foundation

struct WorkspaceDraft: Hashable {
    let workspace_id = UUID().uuidString.lowercased()
    let secret_key: String

    init() {
        let key = SymmetricKey(size: .bits128)
        secret_key = key.withUnsafeBytes { Data($0).base64EncodedString() }
            .replacingOccurrences(of: "+", with: "-")
            .replacingOccurrences(of: "/", with: "_")
            .replacingOccurrences(of: "=", with: "")
    }

    @MainActor
    func create() async -> Bool {
        let digest = SHA256.hash(data: Data(secret_key.utf8))
        let verifier = digest.map { String(format: "%02x", $0) }.joined()
        let reply: CreatedWorkspace? = await workspace_request([
            "action": "create_workspace",
            "workspace_id": workspace_id,
            "recovery_verifier": verifier,
        ])

        return reply?.workspace_id == workspace_id
    }

    private struct CreatedWorkspace: Decodable {
        let workspace_id: String
    }
}
