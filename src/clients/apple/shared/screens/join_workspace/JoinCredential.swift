import CryptoKit
import Foundation

enum JoinCredential: Equatable {
    case invite(String)
    case key(String)

    static func is_complete_key(_ text: String) -> Bool {
        text.trimmingCharacters(in: .whitespacesAndNewlines).utf8.count == 22
    }

    static func invite_id(_ url: URL) -> String? {
        guard let parts = URLComponents(url: url, resolvingAgainstBaseURL: false),
              parts.scheme?.lowercased() == "agent",
              parts.host?.lowercased() == "workspace",
              parts.user == nil, parts.password == nil, parts.port == nil,
              parts.query == nil, parts.fragment == nil else { return nil }

        let path = parts.percentEncodedPath.components(separatedBy: "/")
        guard path.count == 3, path[0].isEmpty, path[1] == "invite",
              let id = UUID(uuidString: path[2]) else { return nil }

        return id.uuidString.lowercased()
    }

    @MainActor
    func preview() async -> PreviewReply? {
        switch self {
        case .invite(let id):
            return await workspace_request(["action": "preview_invite", "invite_id": id])
        case .key(let secret):
            let digest = SHA256.hash(data: Data(secret.utf8))
            let verifier = digest.map { String(format: "%02x", $0) }.joined()
            return await workspace_request(["action": "preview_recovery", "recovery_verifier": verifier])
        }
    }

    @MainActor
    func join() async -> JoinReply? {
        switch self {
        case .invite(let id):
            let reply: JoinReply? = await workspace_request(["action": "begin_link", "invite_id": id])
            return reply?.status == "approved" || reply?.request_id != nil ? reply : nil
        case .key(let secret):
            let reply: JoinReply? = await workspace_request(["action": "link_workspace_with_key", "secret_key": secret])
            return reply?.workspace_id == nil ? nil : reply
        }
    }

    struct PreviewReply: Decodable {
        let workspace: Grant?
    }

    struct Grant: Decodable {
        let name: String
        let admin: Bool
        let tool: Bool
    }

    struct JoinReply: Decodable {
        let workspace_id: String?
        let request_id: String?
        let status: String?
    }

}
