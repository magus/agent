import SwiftUI
import UIKit

struct JoinKeyInput: UIViewRepresentable {
    @Binding var input: String
    @FocusState.Binding var editing: Bool
    let retry: () -> Void

    func makeUIView(context: Context) -> Field {
        let field = Field()
        field.placeholder = String(localized: "Paste secret key")
        field.isSecureTextEntry = true
        field.autocapitalizationType = .none
        field.autocorrectionType = .no
        field.font = .preferredFont(forTextStyle: .body)
        field.adjustsFontForContentSizeCategory = true
        field.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        let begin = UIAction { [weak field] _ in
            editing = true
            field?.resume_editing()
        }
        field.addAction(begin, for: .editingDidBegin)

        let change = UIAction { [weak field] _ in
            guard let field, !field.restoring else { return }
            let value = field.text ?? ""

            // Pasting the same key after a lost reply should start another lookup.
            if value == input && !value.isEmpty {
                retry()
            } else {
                input = value
            }
        }
        field.addAction(change, for: .editingChanged)

        let submit = UIAction { [weak field] _ in field?.resignFirstResponder() }
        field.addAction(submit, for: .editingDidEndOnExit)
        field.addAction(UIAction { _ in editing = false }, for: .editingDidEnd)

        return field
    }

    func updateUIView(_ field: Field, context: Context) {
        field.isEnabled = context.environment.isEnabled
        if !field.isEnabled && field.isFirstResponder { field.resignFirstResponder() }

        if field.text != input { field.text = input }
        field.textColor = editing || input.isEmpty ? .label : .clear
    }

    final class Field: UITextField {
        private(set) var restoring = false

        func resume_editing() {
            guard let text, !text.isEmpty else { return }

            // When a secure field regains focus, iOS clears it on the first edit.
            // Reinsert the key so Delete removes only one character.
            restoring = true
            selectAll(nil)
            insertText(text)
            restoring = false
        }

        override func paste(_ sender: Any?) {
            if text?.utf8.count == JoinCredential.key_byte_count { selectAll(nil) }
            super.paste(sender)
        }
    }
}
