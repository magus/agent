import Foundation

#if os(iOS)
import UIKit
#endif

@MainActor
func workspace_request<Result: Decodable>(_ fields: [String: String]) async -> Result? {
    var request = fields
    request["name"] = workspace_device_name
    return await send_workspace_request(request)
}

@MainActor
var workspace_device_name: String {
    #if os(iOS)
    UIDevice.current.name
    #else
    Host.current().localizedName ?? ProcessInfo.processInfo.hostName
    #endif
}

@MainActor
func send_workspace_request<Result: Decodable>(_ request: some Encodable & Sendable) async -> Result? {
    return await Task.detached { [request] in
        guard let data = try? JSONEncoder().encode(request) else { return nil }

        let text = String(decoding: data, as: UTF8.self)
        guard let response = text.withCString({ agent_request($0) }) else { return nil }
        defer { agent_string_free(response) }

        let payload = Data(String(cString: response).utf8)
        let reply = try? JSONDecoder().decode(WorkspaceReply<Result>.self, from: payload)
        return reply?.ok == true ? reply?.result : nil
    }.value
}

private struct WorkspaceReply<Result: Decodable>: Decodable {
    let ok: Bool
    let result: Result?
}
