import SwiftUI

@main
struct AgentApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    var body: some Scene {
        Window("Agent", id: "agent") {
            Welcome()
                .frame(minWidth: 320, minHeight: 360)
        }
        .windowStyle(.hiddenTitleBar)
        .windowBackgroundDragBehavior(.enabled)
        .defaultSize(width: 960, height: 720)
    }
}
