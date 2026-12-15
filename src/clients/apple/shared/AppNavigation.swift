import SwiftUI

struct AppNavigation: View {
    @Environment(ToastPresenter.self) private var toast
    @Environment(\.scenePhase) private var scene_phase
    @AppStorage("selected-workspace-id") private var selected_id = ""
    @State private var workspace: WorkspaceMembership?
    @State private var available: Welcome.Availability = .checking
    @State private var refresh = 0
    @State private var connected = true
    @State private var draft: WorkspaceDraft?
    @State private var join: JoinEntry?

    private struct JoinEntry: Identifiable {
        let id = UUID()
        let invite: String
    }

    var body: some View {
        navigation
            #if AGENT_DEBUG
            .modifier(DebugOverlay(launching: available == .checking, has_workspace: workspace != nil))
            #endif
            .sheet(isPresented: Binding(get: { join != nil }, set: { if !$0 { join = nil } })) {
                if let entry = join {
                    JoinWorkspace(invite: entry.invite, back: { join = nil }) { preferred_id in
                        guard join?.id == entry.id else { return }
                        join = nil
                        if let preferred_id { selected_id = preferred_id }
                        refresh += 1
                    }
                    .id(entry.id)
                    #if os(iOS)
                    .presentationDragIndicator(.visible)
                    #endif
                }
            }
            .task(id: refresh) {
                let membership_list = await WorkspaceMembership.load()
                guard !Task.isCancelled else { return }
                connected = membership_list != nil
                guard let membership_list else {
                    available = .unavailable
                    return
                }
                workspace = membership_list.first { $0.id == selected_id } ?? membership_list.first
                selected_id = workspace?.id ?? ""
                available = .available
            }
            .onChange(of: scene_phase) { previous, phase in
                if previous == .inactive && phase == .active && workspace != nil { refresh += 1 }
            }
            .onOpenURL { url in
                guard JoinCredential.invite_id(url) != nil else { return }
                toast.dismiss()
                draft = nil
                join = JoinEntry(invite: url.absoluteString)
            }
    }

    @ViewBuilder private var navigation: some View {
        #if os(macOS)
        ZStack {
            landing
                .opacity(draft == nil ? 1 : 0)
                .accessibilityHidden(draft != nil)
                .disabled(draft != nil)

            if let draft { save_key(draft) }
        }
        #else
        NavigationStack {
            landing.navigationDestination(item: $draft, destination: save_key)
        }
        #endif
    }

    @ViewBuilder private var landing: some View {
        if let workspace {
            WorkspaceHome(workspace: workspace, connected: connected)
        } else {
            Welcome(create_workspace: {
                toast.dismiss()
                draft = WorkspaceDraft()
            }, join_workspace: {
                toast.dismiss()
                join = JoinEntry(invite: "")
            }, availability: available, retry: {
                available = .checking
                refresh += 1
            })
        }
    }

    private func save_key(_ current: WorkspaceDraft) -> some View {
        SaveKey(draft: current, back: { draft = nil }) {
            guard draft == current else { return }
            draft = nil
            selected_id = current.workspace_id
            refresh += 1
            toast.show("Workspace created", kind: .success)
        }
    }
}
