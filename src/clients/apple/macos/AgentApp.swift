import SwiftUI

@main
struct AgentApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @State private var state = AppState()

    var body: some Scene {
        Window("Agent", id: "agent") {
            ToastHost {
                AppNavigation(state: state)
                    .frame(minWidth: 320, minHeight: 360)
                    .allowsWindowActivationEvents(true)
            }
        }
        .windowStyle(.hiddenTitleBar)
        .windowBackgroundDragBehavior(.disabled)
        .defaultSize(width: 960, height: 720)
        .commands {
            AboutCommand()
            MacSettingsCommand()
        }
    }
}
