import Foundation
import Observation

@MainActor
@Observable
final class WorkspaceState: Identifiable {
    let id: String
    private var membership: WorkspaceMembership
    private var saved_devices: DeviceList?
    private(set) var clients: ClientList?
    private var pending_name: String?
    private var pending_device: (id: String, details: DeviceDetails)?
    private var pending_decision: String?
    @ObservationIgnored private var latest_read = 0
    private(set) var device_revision = 0

    init(_ membership: WorkspaceMembership) {
        id = membership.id
        self.membership = membership
    }

    var name: String { pending_name ?? membership.name }
    var admin: Bool { membership.admin }
    var tool: Bool { this_device.access.tool }
    var device_name: String { this_device.name }
    var saving_device: Bool { pending_device != nil || pending_decision != nil }
    var only_admin: Bool { saved_devices?.only_admin == true }

    private var this_device: DeviceDetails {
        if let pending_device, pending_device.id == saved_devices?.viewer_id {
            return pending_device.details
        }
        return membership.device
    }

    var devices: DeviceList? {
        guard var list = saved_devices else { return nil }
        if let pending_device {
            list.set_details(pending_device.details, for: pending_device.id)
        }
        if let pending_decision { list.request_by_id.removeValue(forKey: pending_decision) }
        return list
    }

    func update(_ membership: WorkspaceMembership) {
        let device_changed = membership.device != self.membership.device
        self.membership = membership
        guard membership.admin else {
            discard_admin_data()
            return
        }
        if device_changed, let viewer = saved_devices?.viewer_id, saved_devices?.access_by_device[viewer] != nil {
            saved_devices?.set_details(membership.device, for: viewer)
            device_revision += 1
        }
    }

    func discard_admin_data() {
        membership.admin = false
        saved_devices = nil
        clients = nil
        pending_device = nil
        pending_decision = nil
        pending_name = nil
        device_revision += 1
    }

    func rename(to new_name: String) async -> Bool {
        guard admin, pending_name == nil else { return false }
        pending_name = new_name
        struct Reply: Decodable { let name: String }
        let reply: Reply? = await workspace_request([
            "action": "rename_workspace",
            "workspace_id": id,
            "workspace_name": new_name,
        ])
        guard pending_name != nil else { return false }
        pending_name = nil
        guard let reply else { return false }
        membership.name = reply.name
        return true
    }

    func refresh_devices() async -> Bool? {
        guard admin else { return nil }
        latest_read += 1
        let read = latest_read
        let revision = device_revision
        let reply = await DeviceRequests(workspace_id: id).load()
        guard !Task.isCancelled, revision == device_revision, read == latest_read else { return nil }
        guard let reply else { return false }
        saved_devices = reply
        return true
    }

    func refresh_clients() async -> Bool? {
        guard admin else { return nil }
        let reply = await ClientList.load(workspace_id: id)
        // Losing Admin access ends this session's use of the list, even if access returns.
        guard !Task.isCancelled, admin else { return nil }
        guard let reply else { return false }
        clients = reply
        return true
    }

    func save(_ change: DeviceEdit) async -> DeviceEdit.Result? {
        guard admin, !saving_device, let viewer = saved_devices?.viewer_id else { return nil }
        // Only the draft sent to the service may contain a recovery key.
        pending_device = (change.id, change.updated)
        let result = await DeviceRequests(workspace_id: id).save(change)
        guard pending_device != nil else { return nil }
        pending_device = nil
        if result == .saved {
            saved_devices?.set_details(change.updated, for: change.id)
            if change.id == viewer {
                membership.device = change.updated
                if !admin { discard_admin_data() }
            }
        }
        if admin && (result == .saved || result == .changed) { device_revision += 1 }
        return result
    }

    func decide(request_id: String, approve: Bool) async -> Bool {
        guard admin, !saving_device, saved_devices?.request_by_id[request_id] != nil else { return false }
        pending_decision = request_id
        let success = await DeviceRequests(workspace_id: id).decide(request_id: request_id, approve: approve)
        guard pending_decision != nil else { return false }
        pending_decision = nil
        if success { saved_devices?.request_by_id.removeValue(forKey: request_id) }
        device_revision += 1
        return success
    }
}
