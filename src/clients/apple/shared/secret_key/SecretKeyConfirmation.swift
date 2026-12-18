import SwiftUI

struct SecretKeyConfirmation: View {
    let title: LocalizedStringKey
    var role: ButtonRole? = nil
    let saving: Bool
    let confirm: () -> Void

    @State private var ready_to_confirm = false
    @State private var key_saved = false

    var body: some View {
        ActionButton(
            key_saved ? title : "I saved my key",
            prominent: true,
            role: key_saved ? role : nil,
            working: saving
        ) {
            guard ready_to_confirm, !saving else { return }
            if key_saved {
                confirm()
            } else {
                withAnimation(.interaction) { key_saved = true }
            }
        }
        .contentTransition(.opacity)
        .disabled(!ready_to_confirm || saving)
        .animation(.interaction, value: ready_to_confirm)
        .task {
            ready_to_confirm = false
            try? await Task.sleep(for: .seconds(3))
            guard !Task.isCancelled else { return }

            ready_to_confirm = true
        }
    }
}
