import Foundation

@main
@MainActor
struct AppStateTest {
    static func main() async {
        let suite = "app-state-\(UUID())"
        let defaults = UserDefaults(suiteName: suite)!
        defer { defaults.removePersistentDomain(forName: suite) }
        let state = AppState(defaults: defaults)
        let a = WorkspaceMembership(id: "a", name: "Bay", admin: true, tool: false, device_name: "Mac")
        let b = WorkspaceMembership(id: "b", name: "Park", admin: true, tool: false, device_name: "Phone")

        state.update(WorkspaceList(memberships: [a, b], pending_requests: []))
        state.selected_id = a.id
        let bay = state.selected_workspace!
        precondition(bay.devices == nil)
        read_devices = { devices("Mac") }
        _ = await bay.refresh_devices()

        state.selected_id = b.id
        let park = state.selected_workspace!
        precondition(park.devices == nil)
        read_devices = { devices("Phone") }
        _ = await park.refresh_devices()
        state.update(WorkspaceList(memberships: [b, a], pending_requests: []))
        state.selected_id = a.id
        precondition(state.selected_workspace === bay)
        precondition(bay.devices?.name_by_device["viewer"] == "Mac")
        precondition(park.devices?.name_by_device["viewer"] == "Phone")

        let relaunched = AppState(defaults: defaults)
        relaunched.update(WorkspaceList(memberships: [b, a], pending_requests: []))
        precondition(relaunched.selected_workspace?.id == a.id)
        precondition(relaunched.selected_workspace?.devices == nil)

        state.update(nil)
        read_devices = { nil }
        let refreshed = await bay.refresh_devices()
        precondition(refreshed == false && state.connection == .offline)
        precondition(bay.devices?.name_by_device["viewer"] == "Mac")

        await check_clients(bay, park)
        await check_edits(bay)

        // A new grant must start empty even if an old read returns after access is restored.
        read_devices = {
            var revoked = a
            revoked.admin = false
            state.update(WorkspaceList(memberships: [revoked, b], pending_requests: []))
            precondition(!bay.admin && bay.devices == nil)
            state.update(WorkspaceList(memberships: [a, b], pending_requests: []))
            return devices("Old Mac")
        }
        read_clients = {
            _ = await bay.refresh_devices()
            return clients("Old")
        }
        _ = await bay.refresh_clients()
        precondition(bay.devices == nil && state.selected_workspace?.devices == nil)
        precondition(bay.clients == nil && state.selected_workspace?.clients == nil)
        precondition(state.workspace_list.last === park)
        state.update(WorkspaceList(memberships: [a], pending_requests: []))
        precondition(park.devices == nil)
    }

    private static func check_clients(_ workspace: WorkspaceState, _ other: WorkspaceState) async {
        precondition(workspace.clients == nil)
        let failed = await workspace.refresh_clients()
        precondition(failed == false && workspace.clients == nil)

        read_clients = { clients("Build") }
        _ = await workspace.refresh_clients()
        precondition(workspace.clients?.client_by_id["client"]?.name == "Build")
        precondition(other.clients == nil)

        // Keep the list through an outage.
        read_clients = { nil }
        let refreshed = await workspace.refresh_clients()
        precondition(refreshed == false && workspace.clients != nil)
    }

    private static func check_edits(_ workspace: WorkspaceState) async {
        let viewer = workspace.devices!.members(at: .now)[0]
        var edit = DeviceEdit(viewer)
        edit.updated.name = "Studio"

        send_change = {
            precondition(workspace.device_name == "Studio")
            precondition(workspace.devices?.name_by_device["viewer"] == "Studio")
            return nil
        }
        _ = await workspace.save(edit)
        precondition(workspace.device_name == "Mac")
        precondition(workspace.devices?.name_by_device["viewer"] == "Mac")

        // Finish a write while a read of the previous value is still in flight.
        read_devices = {
            send_change = { ["status": "saved"] }
            _ = await workspace.save(edit)
            return devices("Mac")
        }
        _ = await workspace.refresh_devices()
        precondition(workspace.device_name == "Studio")
        precondition(workspace.devices?.name_by_device["viewer"] == "Studio")

        send_change = {
            precondition(workspace.name == "Lake")
            return nil
        }
        _ = await workspace.rename(to: "Lake")
        precondition(workspace.name == "Bay")
        send_change = { ["name": "Lake"] }
        _ = await workspace.rename(to: "Lake")
        precondition(workspace.name == "Lake")

        send_change = {
            precondition(workspace.devices?.pending_list.isEmpty == true)
            return nil
        }
        _ = await workspace.decide(request_id: "request", approve: true)
        precondition(workspace.devices?.pending_list.count == 1)
        send_change = { [:] }
        _ = await workspace.decide(request_id: "request", approve: true)
        precondition(workspace.devices?.pending_list.isEmpty == true)
    }

    private static func clients(_ name: String) -> ClientList {
        ClientList(client_by_id: ["client": .init(name: name, pairing: nil, last_seen: nil)])
    }

    private static func devices(_ name: String) -> DeviceList {
        let access = DeviceAccess(admin: true, tool: false)
        let request = DeviceList.Request(device: .init(name: "Other"), access: access, expires_at: 100)
        return DeviceList(
            viewer_id: "viewer",
            request_by_id: ["request": request],
            access_by_device: ["viewer": access],
            name_by_device: ["viewer": name],
            last_contact_by_device: [:]
        )
    }
}

// Resolve service calls at the exact point where a navigation or save races a reply.
@MainActor private var read_devices: () async -> DeviceList? = { nil }
@MainActor private var read_clients: () async -> ClientList? = { nil }
@MainActor private var send_change: () -> [String: String]? = { nil }
let workspace_device_name = "Mac"

@MainActor
func workspace_request<Result: Decodable>(_ fields: [String: String]) async -> Result? {
    if fields["action"] == "workspace_devices" { return await read_devices() as? Result }
    if fields["action"] == "workspace_clients" { return await read_clients() as? Result }
    return await send_workspace_request(fields)
}

@MainActor
func send_workspace_request<Result: Decodable>(_ request: some Encodable) async -> Result? {
    guard let reply = send_change() else { return nil }
    let bytes = try! JSONEncoder().encode(reply)
    return try! JSONDecoder().decode(Result.self, from: bytes)
}
