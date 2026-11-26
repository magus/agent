import SwiftUI

struct StartupErrorView: View {
    let message: String
    let retry: () -> Void

    var body: some View {
        ContentUnavailableView {
            Label(title, systemImage: "macwindow")
        } description: {
            EmptyView()
        } actions: {
            #if os(macOS)
            if let other_app {
                Button("Switch to Agent") {
                    Task { await switch_to(other_app) }
                }
                .buttonStyle(.borderedProminent)
            } else {
                retry_button
            }
            #else
            retry_button
            #endif
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .error_toast(can_switch ? nil : message)
    }

    private var retry_button: some View {
        Button("Try Again", action: retry)
            .buttonStyle(.borderedProminent)
    }

    private var title: String {
        can_switch ? "Agent is already open" : "Agent couldn’t start"
    }

    private var can_switch: Bool {
        #if os(macOS)
        other_app != nil
        #else
        false
        #endif
    }

    #if os(macOS)
    private var other_app: NSRunningApplication? {
        guard message == "Agent device service is already running",
              let identifier = Bundle.main.bundleIdentifier else { return nil }
        return NSRunningApplication.runningApplications(withBundleIdentifier: identifier).first { app in
            app.processIdentifier != ProcessInfo.processInfo.processIdentifier
                && app.activationPolicy == .regular
        }
    }

    private func switch_to(_ app: NSRunningApplication) async {
        guard !app.isTerminated, let url = app.bundleURL else {
            retry()
            return
        }

        // Reopening also restores the chat if its window was closed.
        let configuration = NSWorkspace.OpenConfiguration()
        do {
            let opened = try await NSWorkspace.shared.openApplication(at: url, configuration: configuration)
            if opened.processIdentifier == app.processIdentifier {
                NSApp.terminate(nil)
            } else {
                retry()
            }
        } catch {
            retry()
        }
    }
    #endif
}
