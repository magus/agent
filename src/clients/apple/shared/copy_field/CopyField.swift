import SwiftUI
import UniformTypeIdentifiers

struct CopyField: View {
    enum Kind { case secret_key, invite }

    let kind: Kind
    let value: String
    @Binding var copied_at: Date?
    @Environment(\.accessibilityReduceMotion) private var reduce_motion

    private var action_label: String { kind == .invite ? "Copy link" : "Copy secret key" }
    private var confirmation: String { kind == .invite ? "Link copied" : "Secret key copied" }
    private var copied: Bool { copied_at != nil }

    var body: some View {
        HStack(spacing: 8) {
            switch kind {
            case .secret_key:
                ScrollView(.horizontal) {
                    Text(verbatim: value)
                        .font(.body.monospaced())
                        .fixedSize()
                        .accessibilityLabel("Secret key")
                        .accessibilityValue(value)
                        .accessibilityIdentifier("workspace-secret-key")
                }
                .scrollIndicators(.hidden)
            case .invite:
                Text(verbatim: value)
                    .font(.body.monospaced())
                    .lineLimit(1)
                    .truncationMode(.middle)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityLabel("Invite link")
                    .accessibilityValue(value)
                    .accessibilityIdentifier("invite-link")
            }

            Button(action: copy) {
                CopyFeedbackIcon(progress: copied ? 1 : 0, reduce_motion: reduce_motion)
                    .unredacted()
                    .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
                    .frame(width: 44, height: 44)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(copied ? confirmation : action_label)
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

    static var invite_placeholder: some View {
        let blank_link = String(repeating: "0", count: 64)
        return CopyField(kind: .invite, value: blank_link, copied_at: .constant(nil))
            .redacted(reason: .placeholder)
            .disabled(true)
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }

    private func copy() {
        #if os(macOS)
        // Keep the secret key off Universal Clipboard.
        let clipboard = NSPasteboard.general
        clipboard.prepareForNewContents(with: kind == .secret_key ? .currentHostOnly : [])
        guard clipboard.setString(value, forType: .string) else { return }
        #else
        UIPasteboard.general.setItems([[UTType.plainText.identifier: value]], options: [.localOnly: kind == .secret_key])
        #endif

        withAnimation(.interaction) { copied_at = .now }
        AccessibilityNotification.Announcement(confirmation).post()
    }
}
