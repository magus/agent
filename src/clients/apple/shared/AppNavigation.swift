import SwiftUI

struct AppNavigation: View {
    @Environment(ToastPresenter.self) private var toast
    @State private var draft: WorkspaceDraft?

    var body: some View {
        #if os(macOS)
        ZStack {
            welcome
                .opacity(draft == nil ? 1 : 0)
                .accessibilityHidden(draft != nil)
                .disabled(draft != nil)

            if let draft {
                save_key(draft)
            }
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
        })
    }

    private func save_key(_ draft: WorkspaceDraft) -> some View {
        SaveKey(draft: draft, back: { self.draft = nil }) {
            self.draft = nil
            toast.show("Workspace created", kind: .success)
        }
    }
}
