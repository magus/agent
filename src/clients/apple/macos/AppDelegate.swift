#if os(macOS)
import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        Task { await serve_tools() }
    }

    /// Workspaces with Tool access can use this Mac while Agent runs, even with no window open.
    private func serve_tools() async {
        struct Started: Decodable {}
        // Holds this Mac's screenshots and saved tool calls.
        let directory = URL.applicationSupportDirectory.appending(path: "Agent")
        let started: Started? = await workspace_request([
            "action": "serve_tools", "directory": directory.path,
        ])
        if started == nil { NSLog("This Mac's tools could not start.") }
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }
}
#endif
