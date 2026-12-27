import Foundation
import Observation

@MainActor
@Observable
final class AppState {
    enum Connection { case checking, online, offline }

    private(set) var connection = Connection.checking
    private(set) var workspace_list: [WorkspaceState] = []
    private(set) var pending_requests: [WorkspaceList.Request] = []
    var selected_id: String {
        didSet {
            if selected_id != oldValue { defaults.set(selected_id, forKey: "selected-workspace-id") }
        }
    }

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        selected_id = defaults.string(forKey: "selected-workspace-id") ?? ""
    }

    var selected_workspace: WorkspaceState? {
        workspace_list.first { $0.id == selected_id } ?? workspace_list.first
    }

    var is_empty: Bool { workspace_list.isEmpty && pending_requests.isEmpty }

    func update(_ reply: WorkspaceList?) {
        guard let reply else {
            connection = .offline
            return
        }

        connection = .online
        pending_requests = reply.pending_requests

        // Keep each workspace's data across selection changes and list reordering.
        var previous_by_id = Dictionary(uniqueKeysWithValues: workspace_list.map { ($0.id, $0) })
        workspace_list = reply.memberships.map { membership in
            guard let workspace = previous_by_id.removeValue(forKey: membership.id) else {
                return WorkspaceState(membership)
            }
            // A new grant must not inherit work from an earlier Admin session.
            if membership.admin && !workspace.admin { return WorkspaceState(membership) }
            workspace.update(membership)
            return workspace
        }
        for removed in previous_by_id.values { removed.discard_admin_data() }
    }
}
