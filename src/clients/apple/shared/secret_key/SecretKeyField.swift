import SwiftUI
import UniformTypeIdentifiers

struct SecretKeyField: View {
    let secret_key: String
    @Binding var copied_at: Date?
    @Environment(\.accessibilityReduceMotion) private var reduce_motion

    private var copied: Bool { copied_at != nil }

    var body: some View {
        HStack(spacing: 8) {
            ScrollView(.horizontal) {
                Text(verbatim: secret_key)
                    .font(.body.monospaced())
                    .fixedSize()
                    .accessibilityLabel("Secret key")
                    .accessibilityValue(secret_key)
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

    private func copy_key() {
        #if os(macOS)
        let clipboard = NSPasteboard.general
        clipboard.clearContents()
        guard clipboard.setString(secret_key, forType: .string) else { return }
        #else
        UIPasteboard.general.setItems([[UTType.plainText.identifier: secret_key]], options: [.localOnly: true])
        #endif

        withAnimation(.interaction) { copied_at = .now }
        AccessibilityNotification.Announcement("Secret key copied").post()
    }
}
