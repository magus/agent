import Foundation

#if os(iOS)
import UIKit
#endif

@MainActor
func check_workspace_service() async -> Bool {
    #if os(iOS)
    let name = UIDevice.current.name
    #else
    let name = Host.current().localizedName ?? ProcessInfo.processInfo.hostName
    #endif

    return await Task.detached {
        let request = ["action": "workspace_memberships", "name": name]
        guard let data = try? JSONEncoder().encode(request) else { return false }

        let text = String(decoding: data, as: UTF8.self)
        guard let response = text.withCString({ agent_request($0) }) else { return false }
        defer { agent_string_free(response) }

        let payload = Data(String(cString: response).utf8)
        let reply = try? JSONDecoder().decode(MembershipReply.self, from: payload)
        return reply?.ok == true && reply?.result?.workspace_list != nil
    }.value
}

private struct MembershipReply: Decodable {
    struct Memberships: Decodable {
        let workspace_list: [String]
    }

    let ok: Bool
    let result: Memberships?
}
