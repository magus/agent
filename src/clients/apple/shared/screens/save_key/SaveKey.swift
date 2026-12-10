import SwiftUI
import UniformTypeIdentifiers

struct SaveKey: View {
    let draft: WorkspaceDraft
    let back: () -> Void
    let created: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @Environment(ToastPresenter.self) private var toast
    @State private var ready_to_confirm = false
    @State private var saving = false
    @State private var key_saved = false
    @State private var copied_at: Date?

    private var copied: Bool { copied_at != nil }

    var body: some View {
        content
            .task(id: draft.workspace_id) {
                ready_to_confirm = false
                try? await Task.sleep(for: .seconds(3))
                guard !Task.isCancelled else { return }

                ready_to_confirm = true
            }
    }

    private var content: some View {
        #if os(macOS)
        GeometryReader { viewport in
            ScrollView {
                VStack(alignment: .leading, spacing: 24) {
                    Text("Secret key")
                        .font(.largeTitle.weight(.semibold))
                        .accessibilityAddTraits(.isHeader)

                    key_field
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
                        key_field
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

    private var key_field: some View {
        HStack(spacing: 8) {
            ScrollView(.horizontal) {
                Text(verbatim: draft.secret_key)
                    .font(.body.monospaced())
                    .fixedSize()
                    .accessibilityLabel("Secret key")
                    .accessibilityValue(draft.secret_key)
                    .accessibilityIdentifier("workspace-secret-key")
            }
            .scrollIndicators(.hidden)

            Button(action: copy_key) {
                CopyFeedbackIcon(progress: copied ? 1 : 0, reduce_motion: reduce_motion)
                    .frame(width: 44, height: 44)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(copied ? "Secret key copied" : "Copy secret key")
            .task(id: copied_at) {
                guard copied else { return }

                // Hold the checkmark for three seconds after the 400 ms transition.
                try? await Task.sleep(for: .milliseconds(3400))
                guard !Task.isCancelled else { return }
                withAnimation(.interaction) { copied_at = nil }
            }
        }
        .padding(.leading, 12)
        .padding(.trailing, 2)
        .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))
    }

    private var confirmation: some View {
        ActionButton(key_saved ? "Create workspace" : "I saved my key", prominent: true, working: saving) {
            guard ready_to_confirm, !saving else { return }
            if key_saved {
                create_workspace()
            } else {
                withAnimation(.interaction) { key_saved = true }
            }
        }
        .contentTransition(.opacity)
        .disabled(!ready_to_confirm || saving)
        .animation(.interaction, value: ready_to_confirm)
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

    private func copy_key() {
        #if os(macOS)
        let clipboard = NSPasteboard.general
        clipboard.clearContents()
        guard clipboard.setString(draft.secret_key, forType: .string) else { return }
        #else
        UIPasteboard.general.setItems([[UTType.plainText.identifier: draft.secret_key]], options: [.localOnly: true])
        #endif

        withAnimation(.interaction) { copied_at = .now }
        AccessibilityNotification.Announcement("Secret key copied").post()
    }
}
