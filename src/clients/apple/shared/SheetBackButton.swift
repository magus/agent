import SwiftUI

struct SheetBackButton: View {
    let action: () -> Void

    var body: some View {
        let button = Button("Back", systemImage: "chevron.backward", action: action)
            .labelStyle(.iconOnly)
            .buttonBorderShape(.circle)
            .controlSize(.large)
            #if os(macOS)
            .keyboardShortcut("[", modifiers: .command)
            #endif

        if #available(iOS 26, macOS 26, *) {
            button.buttonStyle(.glass)
        } else {
            button.buttonStyle(.bordered)
        }
    }
}
