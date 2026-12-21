import SwiftUI

struct RemoveDeviceAccess: View {
    let workspace_id: String
    let change: DeviceEdit
    let last_admin: Bool
    @Binding var saving: Bool
    let save: (DeviceEdit) async -> DeviceEdit.Result?
    let replaced: () -> Void

    @Environment(\.dismiss) private var dismiss
    @State private var key = ""
    @State private var mismatch = false
    @State private var proposed_key: SecretKey?
    @FocusState private var focused: Bool

    var body: some View {
        WorkspaceSheet(saving: saving, cancel: cancel, dismiss_keyboard: { focused = false }) {
            if let proposed_key {
                ReplaceSecretKey(
                    workspace_id: workspace_id,
                    key: proposed_key,
                    saving: $saving,
                    cancel: cancel,
                    replaced: replaced
                )
            } else {
                warning
                if last_admin { verify_key }
                actions
            }
        }
    }

    private var removal: LocalizedStringKey {
        if change.removes_admin && change.removes_tool { return "Remove Admin and Tool access" }
        return change.removes_admin ? "Remove Admin access" : "Remove Tool access"
    }

    private var heading: LocalizedStringKey {
        if last_admin { return "Caution" }
        if change.removes_admin && change.removes_tool { return "Remove Admin and Tool access?" }
        return change.removes_admin ? "Remove Admin access?" : "Remove Tool access?"
    }

    @ViewBuilder private var warning: some View {
        Text(heading)
            .font(.title2.weight(.semibold))
            .foregroundStyle(last_admin ? Color.red : Color.primary)
            .accessibilityAddTraits(.isHeader)

        VStack(alignment: .leading, spacing: 8) {
            if last_admin {
                Text("You will lose access to workspace settings.").bold()
                Text("This is the last Admin device. To add or remove devices again, you’ll need to restore Admin access with the secret key.")
            } else if change.removes_admin {
                Text("This device will lose access to workspace settings and clients.")
            }
            if change.removes_tool {
                Text("Clients will lose access to commands, files, and the desktop on this device.")
            }
        }
        .font(.dialog_body)
        .fixedSize(horizontal: false, vertical: true)
    }

    private var verify_key: some View {
        let label: LocalizedStringKey = "Secret key"

        return VStack(alignment: .leading, spacing: 8) {
            Text(label)
                .font(.subheadline)
                .foregroundStyle(.secondary)

            SecureField("", text: $key)
                .accessibilityLabel(Text(label))
                .focused($focused)
                .textFieldStyle(.plain)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                #endif
                .padding(.horizontal, 12)
                .frame(minHeight: 48)
                .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))
                .disabled(saving)
                .submitLabel(.done)
                .onSubmit { focused = false }
                .onChange(of: key) { if !key.isEmpty { mismatch = false } }
            if mismatch {
                Text("The key doesn’t match.")
                    .font(.dialog_body)
                    .foregroundStyle(.red)
            }
        }
    }

    private var actions: some View {
        VStack(spacing: 12) {
            ActionButton(last_admin ? removal : "Remove access", prominent: true, role: .destructive) {
                focused = false
                var verified = change
                if last_admin { verified.recovery_key = trimmed_key }
                Task {
                    if await save(verified) == .key_mismatch {
                        key = ""
                        mismatch = true
                    }
                }
            }
            .disabled(last_admin && trimmed_key.isEmpty)

            ActionButton("Cancel", action: cancel)

            if last_admin {
                Button {
                    focused = false
                    key = ""
                    mismatch = false
                    proposed_key = SecretKey()
                } label: {
                    Text("Replace secret key")
                        .frame(minHeight: 44)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
            }
        }
        .multilineTextAlignment(.center)
        .disabled(saving)
    }

    private var trimmed_key: String {
        key.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private func cancel() {
        guard !saving else { return }
        if proposed_key != nil {
            proposed_key = nil
        } else {
            dismiss()
        }
    }
}
