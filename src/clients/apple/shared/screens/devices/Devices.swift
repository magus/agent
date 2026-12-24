import SwiftUI

struct Devices: View {
    let requests: DeviceRequests
    @Binding var showing_sheet: Bool
    let back: () -> Void
    let membership_changed: (WorkspaceMembership) -> Void

    @Environment(ToastPresenter.self) private var toast
    @Environment(\.scenePhase) private var scene_phase
    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @State private var list: DeviceList?
    @State private var editing_id: String?
    @State private var removal: DeviceEdit?
    @State private var inviting = false
    @State private var saving = false
    @State private var revision = 0

    var body: some View {
        page
            .background { AppBackground() }
            .sheet(isPresented: $inviting) {
                if let list {
                    InviteDevice(requests: requests, workspace_name: list.workspace_name)
                }
            }
            .sheet(item: $removal) { change in
                RemoveDeviceAccess(
                    workspace_id: requests.workspace_id,
                    change: change,
                    last_admin: change.removes_admin && list?.only_admin == true,
                    saving: $saving,
                    save: save,
                    replaced: back
                )
            }
            .onChange(of: inviting || removal != nil, initial: true) { _, showing in showing_sheet = showing }
            .task(id: revision) { await refresh() }
            .onChange(of: scene_phase) { revision += 1 }
    }

    #if os(macOS)
    private var page: some View {
        scroll
            .safeAreaInset(edge: .top, spacing: 0) {
                HStack {
                    Text("Devices")
                        .font(.largeTitle.weight(.semibold))
                        .accessibilityAddTraits(.isHeader)
                    Spacer()
                    invite_button
                }
                .frame(maxWidth: 540)
                .padding(.horizontal, 24)
                .padding(.top, 24)
                .padding(.bottom, 12)
            }
            .overlay(alignment: .topLeading) {
                MacBackButton(action: back)
                    .padding(.leading, 80)
                    .padding(.top, 2)
                    .frame(maxHeight: .infinity, alignment: .top)
                    .ignoresSafeArea(.container, edges: .top)
            }
            .onExitCommand {
                if editing_id == nil { back() } else { editing_id = nil }
            }
    }
    #else
    private var page: some View {
        scroll
            .navigationTitle("Devices")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .principal) {
                    Text("Devices")
                        .font(.headline)
                        .accessibilityAddTraits(.isHeader)
                        .opacity(toast.current == nil ? 1 : 0)
                        .accessibilityHidden(toast.current != nil)
                        .animation(.interaction, value: toast.current == nil)
                }
                ToolbarItem(placement: .topBarTrailing) { invite_button }
            }
            .scrollDismissesKeyboard(.interactively)
    }
    #endif

    // A modal sheet already blocks the list. Toggling the editor behind it dims the name twice.
    private var saving_in_list: Bool { saving && removal == nil }

    private var invite_button: some View {
        Button {
            editing_id = nil
            inviting = true
        } label: {
            #if os(macOS)
            DeviceIcon("plus")
            #else
            Image(systemName: "plus")
            #endif
        }
        #if os(macOS)
        .buttonStyle(.plain)
        #endif
        .accessibilityLabel("Invite device")
        .help("Invite device")
        .disabled(list == nil || saving_in_list)
    }

    private var scroll: some View {
        GeometryReader { bounds in
            ScrollView {
                VStack(alignment: .leading, spacing: 0) {
                    if let list {
                        rows(list)
                    } else {
                        DeviceListSkeleton()
                    }
                }
                .animation(.interaction, value: list == nil)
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

    private func refresh() async {
        guard scene_phase == .active else { return }
        var reported_failure = false
        while !Task.isCancelled {
            let reply = await requests.load()
            guard !Task.isCancelled else { return }

            if let reply {
                list = reply
                reported_failure = false
            } else if !reported_failure {
                toast.show("Failed to load devices", kind: .error)
                guard list != nil else {
                    back()
                    return
                }
                // Keep an open edit through a connection loss. AppNavigation checks membership.
                reported_failure = true
            }

            do { try await Task.sleep(for: .seconds(5)) }
            catch { return }
        }
    }

    private func decide(request_id: String, approve: Bool) {
        guard !saving else { return }
        toast.dismiss()
        editing_id = nil
        saving = true
        Task {
            let success = await requests.decide(request_id: request_id, approve: approve)
            if !success {
                toast.show(approve ? "Failed to approve request" : "Failed to deny request", kind: .error)
            }
            saving = false
            revision += 1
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
        guard !saving, let list else { return nil }
        toast.dismiss()
        saving = true
        defer { saving = false }
        let result = await requests.save(change)
        switch result {
        case .saved:
            self.list?.access_by_device[change.id] = change.updated.access
            self.list?.name_by_device[change.id] = change.updated.name
            removal = nil
            editing_id = nil
            revision += 1
            if change.id == list.viewer_id {
                membership_changed(WorkspaceMembership(
                    id: requests.workspace_id,
                    name: list.workspace_name,
                    admin: change.updated.access.admin,
                    tool: change.updated.access.tool,
                    device_name: change.updated.name
                ))
            }
        case .name_taken:
            removal = nil
            toast.show("Device name already in use", kind: .error)
        case .changed:
            removal = nil
            editing_id = nil
            revision += 1
            toast.show("Device changed elsewhere", kind: .error)
        case .key_mismatch:
            break
        case nil:
            toast.show("Failed to save changes", kind: .error)
        }
        return result
    }
}
