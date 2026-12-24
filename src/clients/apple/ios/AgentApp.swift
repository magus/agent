import SwiftUI

@main
struct AgentApp: App {
    @State private var state = AppState()

    var body: some Scene {
        WindowGroup {
            ToastHost {
                AppNavigation(state: state)
            }
        }
    }
}
