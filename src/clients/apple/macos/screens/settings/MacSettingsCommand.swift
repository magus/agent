import SwiftUI

struct MacSettingsCommand: Commands {
    @FocusedBinding(\.showing_mac_settings) private var showing_mac_settings

    var body: some Commands {
        CommandGroup(replacing: .appSettings) {
            Button("Settings…") { showing_mac_settings = true }
                .keyboardShortcut(",")
                .disabled(showing_mac_settings != false)
        }
    }
}

extension FocusedValues {
    @Entry var showing_mac_settings: Binding<Bool>?
}
