import SwiftUI

struct MacBackButton: View {
    let action: () -> Void

    var body: some View {
        button
            .accessibilityLabel("Back")
            .keyboardShortcut("[", modifiers: .command)
    }

    @ViewBuilder private var button: some View {
        let control = Button(action: action) {
            Image(systemName: "chevron.backward")
                .font(.system(size: 16, weight: .semibold))
                .frame(width: 36, height: 36)
                .contentShape(.rect)
        }

        if #available(macOS 26, *) {
            control.buttonStyle(MacGlassButtonStyle(kind: .icon))
        } else {
            control.buttonStyle(.bordered).buttonBorderShape(.circle)
        }
    }
}
