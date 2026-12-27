import SwiftUI

struct AppNavigation: View {
    let state: AppState

    @Environment(\.colorScheme) private var color_scheme
    @Environment(ToastPresenter.self) private var toast
    @Environment(\.scenePhase) private var scene_phase
    @State private var choosing = false
    @State private var settings_id: String?
    @State private var page: Page?
    @State private var devices_showing_sheet = false
    @State private var showing_picker = false
    @State private var showing_add = false
    @State private var nested_join: JoinRequest?
    @State private var direct_join: JoinRequest?
    @State private var create_after_dismissal = false

    #if os(macOS)
    @State private var showing_mac_settings = false
    #endif

    @State private var pending: Welcome.Action?
    @State private var greeted = false
    @State private var refresh = 0
    @State private var refreshing = false
    @State private var draft: WorkspaceDraft?

    private struct Page: Hashable {
        enum Screen { case devices, clients }

        let screen: Screen
        let workspace_id: String
    }

    private struct JoinRequest: Identifiable {
        let id = UUID()
        let invite: String
    }

    private var workspace: WorkspaceState? {
        choosing ? nil : state.selected_workspace
    }

    var body: some View {
        navigation
            #if AGENT_DEBUG
            .modifier(DebugOverlay(launching: !greeted, has_workspace: workspace != nil))
            #endif
            #if os(iOS)
            .sheet(isPresented: $showing_picker, onDismiss: picker_dismissed) {
                workspaces
                    .sheet(isPresented: $showing_add) { add_workspace }
                    .presentationDetents([.height(picker_height), .large])
                    .presentationContentInteraction(.scrolls)
                    .presentationDragIndicator(.visible)
            }
            #else
            .focusedSceneValue(\.showing_mac_settings, mac_settings)
            .sheet(isPresented: $showing_mac_settings) {
                MacSettings()
                    .presentationBackground(sheet_background)
            }
            .sheet(isPresented: $showing_picker, onDismiss: picker_dismissed) {
                if let request = nested_join {
                    join_workspace(request, from_add: true)
                } else if showing_add {
                    add_workspace
                } else {
                    workspaces
                        .frame(width: 420, height: picker_height)
                        .onExitCommand { showing_picker = false }
                        .background { OutsideSheetClick { showing_picker = false } }
                }
            }
            #endif
            .sheet(item: settings_workspace) { workspace in
                WorkspaceSettings(workspace: workspace, renamed: { refresh += 1 })
            }
            .sheet(item: $direct_join) { request in
                join_workspace(request, from_add: false)
                    #if os(iOS)
                    .presentationDragIndicator(.visible)
                    #endif
            }
            .task(id: refresh) { await load() }
            .task(id: polling_interval) {
                guard let interval = polling_interval else { return }
                while !Task.isCancelled {
                    do { try await Task.sleep(for: interval) }
                    catch { return }
                    refresh += 1
                }
            }
            .onChange(of: scene_phase) { previous, phase in
                guard previous == .inactive, phase == .active else { return }
                let retry = state.connection == .offline && greeted && pending == nil
                if !state.is_empty || retry { refresh += 1 }
            }
            .onOpenURL { url in
                guard JoinCredential.invite_id(url) != nil else { return }
                toast.dismiss()
                pending = nil
                create_after_dismissal = false
                draft = nil
                settings_id = nil
                page = nil
                #if os(macOS)
                showing_mac_settings = false
                #endif
                close_picker()
                direct_join = JoinRequest(invite: url.absoluteString)
            }
    }

    #if os(macOS)
    private var mac_settings: Binding<Bool>? {
        // AppKit would queue Settings behind an open sheet and show it later.
        guard !showing_picker, settings_id == nil, direct_join == nil else { return nil }
        guard page?.screen != .devices || !devices_showing_sheet else { return nil }
        return $showing_mac_settings
    }
    #endif

    private var settings_workspace: Binding<WorkspaceState?> {
        Binding(get: {
            guard let workspace, workspace.admin, workspace.id == settings_id else { return nil }
            return workspace
        }, set: { settings_id = $0?.id })
    }

    private var polling_interval: Duration? {
        // Each refresh cancels the one before it. Wait for a slow reply before polling again.
        guard scene_phase == .active, !state.is_empty, !refreshing else { return nil }

        // Membership checks also tell other Admins that this device is online.
        return state.pending_requests.isEmpty ? .seconds(20) : .seconds(5)
    }

    private func load() async {
        refreshing = true
        let revision = refresh
        let reply = await WorkspaceList.load()
        guard !Task.isCancelled, revision == refresh else { return }
        refreshing = false
        state.update(reply)

        let action = pending
        pending = nil
        guard reply != nil else {
            if action != nil { toast.show("Service unavailable", kind: .error) }
            return
        }

        if settings_workspace.wrappedValue == nil { settings_id = nil }
        if workspace?.id != page?.workspace_id || workspace?.admin != true { page = nil }
        if state.workspace_list.isEmpty {
            choosing = !state.is_empty
            if !showing_add { showing_picker = false }
        }
        state.selected_id = workspace?.id ?? ""
        if let action, state.is_empty { select(action) }
    }

    private func open_add() {
        #if os(macOS)
        showing_picker = true
        #else
        showing_picker = workspace != nil
        #endif
        showing_add = true
    }

    private func close_picker() {
        nested_join = nil
        showing_add = false
        showing_picker = false
    }

    private func dismiss_workspace_flow() {
        if showing_picker {
            showing_picker = false
        } else {
            showing_add = false
        }
    }

    private func picker_dismissed() {
        close_picker()
        guard create_after_dismissal else { return }
        create_after_dismissal = false
        draft = WorkspaceDraft()
    }

    private var sheet_background: Color {
        color_scheme == .dark ? .black : .white
    }

    private var add_workspace: some View {
        AddWorkspace(create: {
            create_after_dismissal = true
            dismiss_workspace_flow()
        }, join: {
            nested_join = JoinRequest(invite: "")
        }, back: {
            showing_add = false
            if workspace == nil { showing_picker = false }
        })
        .presentationBackground(sheet_background)
        #if os(iOS)
        .presentationDragIndicator(.visible)
        .sheet(item: $nested_join) { request in
            join_workspace(request, from_add: true)
                .presentationDragIndicator(.visible)
        }
        #endif
    }

    private func join_workspace(_ request: JoinRequest, from_add: Bool) -> some View {
        let active = from_add ? $nested_join : $direct_join
        return JoinWorkspace(invite: request.invite, shows_back: from_add, back: {
            if from_add {
                dismiss_workspace_flow()
            } else {
                direct_join = nil
            }
        }) {
            guard active.wrappedValue?.id == request.id else { return }
            active.wrappedValue = nil
            showing_add = false
            showing_picker = workspace != nil
            choosing = workspace == nil
            refresh += 1
        }
        .id(request.id)
        .presentationBackground(sheet_background)
    }

    private var picker_height: CGFloat {
        let rows = state.workspace_list.count * 52 + state.pending_requests.count * 72
        return CGFloat(min(480, 136 + rows))
    }

    private var workspaces: some View {
        Workspaces(state: state, covered: !greeted, select: { workspace in
            state.selected_id = workspace.id
            choosing = false
            close_picker()
        }, add: open_add, refresh: { refresh += 1 })
        .presentationBackground(sheet_background)
    }

    @ViewBuilder private var navigation: some View {
        #if os(macOS)
        ZStack {
            let covered = draft != nil || page != nil
            landing
                .opacity(covered ? 0 : 1)
                .accessibilityHidden(covered)
                .disabled(covered)

            if let draft { save_key(draft) }
            if let page { page_view(page) }
        }
        #else
        NavigationStack {
            landing
                .navigationDestination(item: $draft, destination: save_key)
                .navigationDestination(item: $page, destination: page_view)
        }
        #endif
    }

    private var landing: some View {
        ZStack {
            // The greeting ends by uncovering this screen. Keep it ready, but out of reach.
            Group {
                if let workspace {
                    WorkspaceHome(
                        workspace: workspace,
                        connected: state.connection == .online,
                        switch_workspace: {
                            showing_picker = true
                            refresh += 1
                        },
                        devices: { page = Page(screen: .devices, workspace_id: workspace.id) },
                        clients: { page = Page(screen: .clients, workspace_id: workspace.id) },
                        settings: { settings_id = workspace.id }
                    )
                }

                if choosing && !state.is_empty {
                    workspaces
                        #if os(iOS)
                        .sheet(isPresented: $showing_add, onDismiss: picker_dismissed) { add_workspace }
                        #endif
                        .frame(maxWidth: 480)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .background { AppBackground() }
                }
            }
            .allowsHitTesting(greeted)
            .accessibilityElement(children: greeted ? .contain : .ignore)
            .accessibilityHidden(!greeted)

            if state.is_empty || !greeted {
                Welcome(
                    select: select,
                    pending: pending,
                    destination: destination,
                    covered: draft != nil || direct_join != nil,
                    greeted: $greeted
                )
            }
        }
    }

    private var destination: WelcomeDestination {
        if state.connection == .checking { return .checking }
        return state.is_empty ? .choices : .workspace
    }

    private func select(_ action: Welcome.Action) {
        guard pending == nil else { return }
        toast.dismiss()

        // Retry the lookup before asking someone who may already belong to a
        // workspace to save a new key or enter an invite.
        guard state.connection == .online else {
            pending = action
            refresh += 1
            return
        }

        switch action {
        case .create: draft = WorkspaceDraft()
        case .join: direct_join = JoinRequest(invite: "")
        }
    }

    @ViewBuilder private func page_view(_ current: Page) -> some View {
        if let workspace, workspace.id == current.workspace_id {
            let back = {
                guard page == current else { return }
                page = nil
                refresh += 1
            }

            switch current.screen {
            case .devices:
                Devices(workspace: workspace, showing_sheet: $devices_showing_sheet, back: back, membership_changed: {
                    if !workspace.admin && page == current { page = nil }
                    refresh += 1
                })
            case .clients:
                Clients(workspace: workspace, back: back)
            }
        }
    }

    private func save_key(_ current: WorkspaceDraft) -> some View {
        SaveKey(draft: current, back: { draft = nil }) {
            guard draft == current else { return }
            draft = nil
            choosing = false
            state.selected_id = current.workspace_id
            refresh += 1
            toast.show("Workspace created", kind: .success)
        }
    }
}
