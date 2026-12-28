#if os(macOS)
import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let desktop_service = DesktopService()

    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApp.setActivationPolicy(.regular)
        do { try desktop_service.start() }
        catch { NSLog("Desktop service could not start: %@", error.localizedDescription) }
        Task { await serve_tools() }
    }

    /// Workspaces with Tool access can use this Mac while Agent runs, even with no window open.
    private func serve_tools() async {
        struct Started: Decodable {}
        guard let directory = try? DesktopService.runtime_directory() else { return }
        let started: Started? = await workspace_request([
            "action": "serve_tools", "directory": directory.path,
        ])
        if started == nil { NSLog("This Mac's tools could not start.") }
    }

    func applicationWillTerminate(_ notification: Notification) {
        desktop_service.stop()
    }

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        false
    }
}
#endif
