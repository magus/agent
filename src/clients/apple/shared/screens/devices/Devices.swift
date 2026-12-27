import SwiftUI

struct Devices: View {
    let workspace: WorkspaceState
    @Binding var showing_sheet: Bool
    let back: () -> Void
    let membership_changed: () -> Void

    @Environment(ToastPresenter.self) private var toast
    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @State private var editing_id: String?
    @State private var removal: DeviceEdit?
    @State private var inviting = false
    @State private var saving = false

    var body: some View {
        page
            .sheet(isPresented: $inviting) {
                InviteDevice(requests: DeviceRequests(workspace_id: workspace.id), workspace_name: workspace.name)
            }
            .sheet(item: $removal) { change in
                RemoveDeviceAccess(
                    workspace_id: workspace.id,
                    change: change,
                    last_admin: change.removes_admin && workspace.only_admin,
                    saving: $saving,
                    save: save,
                    replaced: back
                )
            }
            .onChange(of: inviting || removal != nil, initial: true) { _, showing in showing_sheet = showing }
            .refreshes(
                revision: workspace.device_revision,
                failure: "Failed to load devices",
                loaded: { workspace.devices != nil },
                load: workspace.refresh_devices,
                back: back
            )
    }

    private var page: some View {
        WorkspacePage(
            title: "Devices",
            add_label: "Invite device",
            can_add: workspace.devices != nil && !saving_in_list,
            add: {
                editing_id = nil
                inviting = true
            },
            back: back
        ) {
            scroll
                #if os(iOS)
                .scrollDismissesKeyboard(.interactively)
                #endif
        }
        #if os(macOS)
        .onExitCommand {
            if editing_id == nil { back() } else { editing_id = nil }
        }
        #endif
    }

    // A modal sheet already blocks the list. Toggling the editor behind it dims the name twice.
    private var saving_in_list: Bool { (saving || workspace.saving_device) && removal == nil }

    private var scroll: some View {
        GeometryReader { bounds in
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if let list = workspace.devices {
                        rows(list)
                    } else {
                        DeviceListSkeleton()
                    }
                }
                .animation(.interaction, value: workspace.devices == nil)
                .animation(reduce_motion ? nil : .interaction, value: editing_id)
                .disabled(saving_in_list)
                .frame(maxWidth: 540, alignment: .leading)
                .padding(.horizontal, 24)
                .padding(.vertical, 12)
                .frame(maxWidth: .infinity, minHeight: bounds.size.height, alignment: .top)
                .background {
                    Color.clear.contentShape(.rect).onTapGesture { editing_id = nil }
                }
            }
        }
    }

    @ViewBuilder private func rows(_ list: DeviceList) -> some View {
        if !list.request_by_id.isEmpty {
            let pending_list = list.pending_list
            TimelineView(.periodic(from: .now, by: 1)) { clock in
                ForEach(pending_list, id: \.key) { id, request in
                    let minutes = request.minutes_remaining(at: clock.date)
                    if minutes > 0 {
                        DeviceRequestRow(request: request, minutes: minutes) { approve in
                            decide(request_id: id, approve: approve)
                        }
                        Divider()
                    }
                }
            }
        }

        if list.access_by_device.isEmpty {
            Text("No devices").foregroundStyle(.secondary)
        }

        ForEach(list.members(at: .now)) { member in
            DeviceRow(member: member, editing_id: $editing_id, save: review)
            Divider()
        }
    }

    private func decide(request_id: String, approve: Bool) {
        guard !saving, !workspace.saving_device else { return }
        toast.dismiss()
        editing_id = nil
        Task {
            let success = await workspace.decide(request_id: request_id, approve: approve)
            if !success {
                toast.show(approve ? "Failed to approve request" : "Failed to deny request", kind: .error)
            }
        }
    }

    private func review(_ draft: DeviceEdit) {
        guard draft.valid, !saving else { return }
        guard draft.changed else {
            editing_id = nil
            return
        }

        var change = draft
        change.updated.name = draft.trimmed_name
        if change.removes_admin || change.removes_tool {
            removal = change
        } else {
            Task { _ = await save(change) }
        }
    }

    private func save(_ change: DeviceEdit) async -> DeviceEdit.Result? {
        guard !saving, !workspace.saving_device, let list = workspace.devices else { return nil }
        toast.dismiss()
        saving = true
        defer { saving = false }
        let result = await workspace.save(change)
        switch result {
        case .saved:
            removal = nil
            editing_id = nil
            if change.id == list.viewer_id { membership_changed() }
        case .name_taken:
            removal = nil
            toast.show("Device name already in use", kind: .error)
        case .changed:
            removal = nil
            editing_id = nil
            toast.show("Device changed elsewhere", kind: .error)
        case .key_mismatch:
            break
        case nil:
            toast.show("Failed to save changes", kind: .error)
        }
        return result
    }
}
