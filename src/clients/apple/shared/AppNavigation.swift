import SwiftUI

struct AppNavigation: View {
    @Environment(\.colorScheme) private var color_scheme
    @Environment(ToastPresenter.self) private var toast
    @Environment(\.scenePhase) private var scene_phase
    @AppStorage("selected-workspace-id") private var selected_id = ""
    @State private var workspace: WorkspaceMembership?
    @State private var pending: Welcome.Action?
    @State private var greeted = false
    @State private var refresh = 0
    @State private var connection = Connection.checking
    @State private var draft: WorkspaceDraft?
    @State private var join: JoinEntry?

    private enum Connection { case checking, online, offline }

    private struct JoinEntry: Identifiable {
        let id = UUID()
        let invite: String
    }

    private var sheet_background: Color {
        color_scheme == .dark ? .black : .white
    }

    var body: some View {
        navigation
            #if AGENT_DEBUG
            .modifier(DebugOverlay(launching: !greeted, has_workspace: workspace != nil))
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
                    .presentationBackground(sheet_background)
                    #if os(iOS)
                    .presentationDragIndicator(.visible)
                    #endif
                }
            }
            .task(id: refresh) {
                let membership_list = await WorkspaceMembership.load()
                guard !Task.isCancelled else { return }

                connection = membership_list == nil ? .offline : .online
                let action = pending
                pending = nil
                guard let membership_list else {
                    if action != nil {
                        toast.show("Service unavailable", kind: .error)
                    }
                    return
                }

                workspace = membership_list.first { $0.id == selected_id } ?? membership_list.first
                selected_id = workspace?.id ?? ""
                if let action, workspace == nil { select(action) }
            }
            .onChange(of: scene_phase) { previous, phase in
                guard previous == .inactive, phase == .active else { return }
                let retry = connection == .offline && greeted && pending == nil
                if workspace != nil || retry { refresh += 1 }
            }
            .onOpenURL { url in
                guard JoinCredential.invite_id(url) != nil else { return }
                toast.dismiss()
                pending = nil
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

    private var landing: some View {
        ZStack {
            if let workspace {
                WorkspaceHome(workspace: workspace, connected: connection == .online)
                    .allowsHitTesting(greeted)
                    .accessibilityElement(children: greeted ? .contain : .ignore)
                    .accessibilityHidden(!greeted)
            }

            if workspace == nil || !greeted {
                Welcome(
                    select: select,
                    pending: pending,
                    destination: destination,
                    covered: draft != nil || join != nil,
                    greeted: $greeted
                )
            }
        }
    }

    private var destination: WelcomeDestination {
        if connection == .checking { return .checking }
        return workspace == nil ? .choices : .workspace
    }

    private func select(_ action: Welcome.Action) {
        guard pending == nil else { return }
        toast.dismiss()

        // Retry the lookup before asking someone who may already belong to a
        // workspace to save a new key or enter an invite.
        guard connection == .online else {
            pending = action
            refresh += 1
            return
        }

        switch action {
        case .create: draft = WorkspaceDraft()
        case .join: join = JoinEntry(invite: "")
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
