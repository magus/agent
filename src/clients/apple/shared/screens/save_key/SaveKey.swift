import SwiftUI

struct SaveKey: View {
    let draft: WorkspaceDraft
    let back: () -> Void
    let created: () -> Void

    @Environment(ToastPresenter.self) private var toast
    @State private var saving = false
    @State private var copied_at: Date?

    var body: some View {
        #if os(macOS)
        GeometryReader { viewport in
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    Text("Secret key")
                        .font(.largeTitle.weight(.semibold))
                        .accessibilityAddTraits(.isHeader)

                    CopyField(kind: .secret_key, value: draft.secret_key, copied_at: $copied_at)
                    key_notes
                    confirmation
                }
                .frame(maxWidth: 480)
                .padding(24)
                .frame(maxWidth: .infinity, minHeight: viewport.size.height)
            }
        }
        .background { AppBackground() }
        .overlay(alignment: .topLeading) {
            if !saving {
                MacBackButton(action: back)
                    .padding(.leading, 80)
                    .padding(.top, 2)
                    .frame(maxHeight: .infinity, alignment: .top)
                    .ignoresSafeArea(.container, edges: .top)
            }
        }
        #else
        GeometryReader { viewport in
            ScrollView {
                VStack(spacing: 0) {
                    Spacer(minLength: 0)

                    VStack(alignment: .leading, spacing: 24) {
                        CopyField(kind: .secret_key, value: draft.secret_key, copied_at: $copied_at)
                        key_notes
                    }
                    .padding(24)
                    .frame(maxWidth: 520)

                    // Leave twice as much free space below the key as above it.
                    Spacer(minLength: 0)
                    Spacer(minLength: 0)
                }
                .frame(maxWidth: .infinity, minHeight: viewport.size.height)
            }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) {
            confirmation
                .padding(.horizontal, 24)
                .padding(.vertical, 12)
                .frame(maxWidth: 520)
        }
        .background { AppBackground() }
        .navigationBarBackButtonHidden(saving)
        .navigationTitle("Secret key")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .principal) {
                Text("Secret key")
                    .font(.headline)
                    .accessibilityAddTraits(.isHeader)
                    .opacity(toast.current == nil ? 1 : 0)
                    .accessibilityHidden(toast.current != nil)
                    .animation(.interaction, value: toast.current == nil)
            }
        }
        #endif
    }

    private var key_notes: some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Keep this key private.")
                .font(.title2.weight(.semibold))
                .accessibilityAddTraits(.isHeader)
            Text("Anyone with it can grant Admin access.")
            Text("You’ll need it to recover access if you lose your last Admin device.")
        }
        #if os(macOS)
        .font(.title3)
        #endif
        .fixedSize(horizontal: false, vertical: true)
    }

    private var confirmation: some View {
        SecretKeyConfirmation(title: "Create workspace", saving: saving, confirm: create_workspace)
    }

    private func create_workspace() {
        toast.dismiss()
        withAnimation(.interaction) { copied_at = nil }
        saving = true

        Task {
            if await draft.create() {
                created()
            } else {
                saving = false
                toast.show("Failed to create workspace", kind: .error)
            }
        }
    }
}
