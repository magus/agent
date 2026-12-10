import SwiftUI

struct AppNavigation: View {
    @Environment(ToastPresenter.self) private var toast
    @State private var draft: WorkspaceDraft?
    @State private var join: JoinEntry?

    private struct JoinEntry: Identifiable {
        let id = UUID()
        let invite: String
    }

    var body: some View {
        navigation
            .sheet(isPresented: Binding(get: { join != nil }, set: { if !$0 { join = nil } })) {
                if let entry = join {
                    JoinWorkspace(invite: entry.invite) {
                        guard join?.id == entry.id else { return }
                        join = nil
                    }
                    .id(entry.id)
                    #if os(iOS)
                    .presentationDragIndicator(.visible)
                    #endif
                }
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
            welcome
                .opacity(draft == nil ? 1 : 0)
                .accessibilityHidden(draft != nil)
                .disabled(draft != nil)

            if let draft { save_key(draft) }
        }
        #else
        NavigationStack {
            welcome.navigationDestination(item: $draft, destination: save_key)
        }
        #endif
    }

    private var welcome: some View {
        Welcome(create_workspace: {
            toast.dismiss()
            draft = WorkspaceDraft()
        }, join_workspace: {
            toast.dismiss()
            join = JoinEntry(invite: "")
        })
    }

    private func save_key(_ current: WorkspaceDraft) -> some View {
        SaveKey(draft: current, back: { draft = nil }) {
            guard draft == current else { return }
            draft = nil
            toast.show("Workspace created", kind: .success)
        }
    }
}
