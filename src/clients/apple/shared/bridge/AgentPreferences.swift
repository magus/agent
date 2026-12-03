import Foundation

extension UserDefaults {
    static let agent_preferences: UserDefaults = {
        #if os(macOS)
        if let endpoint = ProcessInfo.processInfo.environment["AGENT_LOCAL_WORKSPACE_SERVICE"] {
            // The macOS preferences daemon shares the app domain even with a different HOME.
            let directory = URL(fileURLWithPath: endpoint).deletingLastPathComponent()
            return UserDefaults(suiteName: directory.appendingPathComponent("preferences").path)!
        }
        #endif
        return .standard
    }()
}
