import Foundation

@MainActor
struct DeviceRequests {
    let workspace_id: String

    func load() async -> DeviceList? {
        await workspace_request(["action": "workspace_devices", "workspace_id": workspace_id])
    }

    func invite(_ access: DeviceAccess) async -> URL? {
        struct Request: Encodable {
            let action = "create_invite"
            let name: String
            let workspace_id: String
            let access: DeviceAccess
        }
        struct Reply: Decodable { let invite_id: UUID }

        let request = Request(name: workspace_device_name, workspace_id: workspace_id, access: access)
        guard let reply: Reply = await send_workspace_request(request) else { return nil }
        let id = reply.invite_id.uuidString.lowercased()
        return URL(string: "agent://workspace/invite/\(id)")
    }

    func decide(request_id: String, approve: Bool) async -> Bool {
        struct Request: Encodable {
            let action = "decide_link"
            let name: String
            let workspace_id: String
            let request_id: String
            let approve: Bool
        }
        struct Reply: Decodable {}

        let request = Request(
            name: workspace_device_name,
            workspace_id: workspace_id,
            request_id: request_id,
            approve: approve
        )
        let reply: Reply? = await send_workspace_request(request)
        return reply != nil
    }

    func save(_ change: DeviceEdit) async -> DeviceEdit.Result? {
        struct Request: Encodable {
            let action = "update_device"
            let name: String
            let workspace_id: String
            let change: DeviceEdit
        }
        struct Reply: Decodable { let status: DeviceEdit.Result }

        let request = Request(name: workspace_device_name, workspace_id: workspace_id, change: change)
        let reply: Reply? = await send_workspace_request(request)
        return reply?.status
    }
}
