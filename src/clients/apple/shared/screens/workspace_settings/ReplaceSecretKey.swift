import SwiftUI

struct ReplaceSecretKey: View {
    let workspace_id: String
    let key: SecretKey
    @Binding var saving: Bool
    let cancel: () -> Void
    let replaced: () -> Void

    @Environment(ToastPresenter.self) private var toast
    @State private var copied_at: Date?

    var body: some View {
        Text("Replace secret key?")
            .font(.title2.weight(.semibold))
            .accessibilityAddTraits(.isHeader)

        VStack(alignment: .leading, spacing: 8) {
            Text("Your old secret key will stop working.").bold()
            Text("Linked devices keep their access.")
            Text("Save this new key before continuing.")
        }
        .font(.dialog_body)
        .fixedSize(horizontal: false, vertical: true)

        CopyField(kind: .secret_key, value: key.value, copied_at: $copied_at)

        VStack(spacing: 12) {
            SecretKeyConfirmation(
                title: "Replace key",
                role: .destructive,
                saving: saving,
                confirm: replace
            )
            ActionButton("Cancel", action: cancel)
                .disabled(saving)
        }
    }

    private func replace() {
        toast.dismiss()
        saving = true
        Task {
            struct Reply: Decodable { let replaced: Bool }
            let reply: Reply? = await workspace_request([
                "action": "replace_secret_key",
                "workspace_id": workspace_id,
                "recovery_verifier": key.verifier,
            ])
            saving = false
            if reply?.replaced == true {
                replaced()
            } else {
                toast.show("Failed to replace secret key", kind: .error)
            }
        }
    }
}
