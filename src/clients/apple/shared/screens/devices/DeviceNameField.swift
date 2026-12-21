import SwiftUI

struct DeviceNameField: View {
    @Binding var name: String
    @FocusState.Binding var focused: Bool
    let submit: () -> Void

    var body: some View {
        TextField("Device name", text: $name)
            .font(.headline)
            .textFieldStyle(.plain)
            .focused($focused)
            .submitLabel(.done)
            .autocorrectionDisabled()
            .onSubmit(submit)
            .background {
                RoundedRectangle(cornerRadius: 7)
                    .fill(.quaternary)
                    .strokeBorder(.primary.opacity(0.2))
                    .padding(.horizontal, -6)
                    .padding(.vertical, -4)
            }
    }
}
