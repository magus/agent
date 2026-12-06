import SwiftUI

@main
struct AgentApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    var body: some Scene {
        Window("Agent", id: "shell") {
            AppBackground()
                .frame(minWidth: 320, minHeight: 240)
        }
        .windowStyle(.hiddenTitleBar)
        .windowBackgroundDragBehavior(.enabled)
        .defaultSize(width: 960, height: 720)
    }
}
