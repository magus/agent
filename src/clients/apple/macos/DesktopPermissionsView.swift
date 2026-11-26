#if os(macOS)
import SwiftUI

struct DesktopPermissionsView: View {
    @State private var permissions = DesktopPermissions()
    @State private var preview_path: String?
    @State private var capturing = false
    @State private var capture_task: Task<Void, Never>?
    @State private var error: String?
    @State private var checked = false
    private let setup = DesktopSetup()

    var body: some View {
        Form {
            permission_row("Accessibility", granted: permissions.accessibility) {
                try await setup.request_accessibility()
            } settings: {
                try await setup.open_accessibility()
            }
            permission_row("Screen & System Audio Recording", granted: permissions.screen_recording) {
                try await setup.request_screen_recording()
            } settings: {
                try await setup.open_screen_recording()
            }
            Button("Check capture") {
                capturing = true
                error = nil
                capture_task = Task {
                    defer {
                        capturing = false
                        capture_task = nil
                    }
                    do {
                        clear_preview()
                        let path = try await setup.capture()
                        if Task.isCancelled {
                            try? FileManager.default.removeItem(atPath: path)
                            return
                        }
                        preview_path = path
                    } catch {
                        if !Task.isCancelled { self.error = error.localizedDescription }
                    }
                }
            }
            .disabled(!permissions.granted || capturing)

            // macOS applies new privacy grants to a running app only after it relaunches.
            if checked && !permissions.granted {
                Text("After turning on Agent in System Settings, quit and reopen Agent.")
                    .foregroundStyle(.secondary)
            }

            if capturing { ProgressView() }
            if let preview_path { ScreenshotView(path: preview_path) }
        }
        .formStyle(.grouped)
        .error_toast(error)
        .frame(minWidth: 460, minHeight: 300)
        .task {
            while !Task.isCancelled {
                do {
                    permissions = try await setup.permissions()
                    checked = true
                    try await Task.sleep(for: .seconds(2))
                } catch is CancellationError { return }
                catch {
                    self.error = error.localizedDescription
                    return
                }
            }
        }
        .onDisappear {
            capture_task?.cancel()
            clear_preview()
        }
    }

    private func permission_row(
        _ title: LocalizedStringKey,
        granted: Bool,
        request: @escaping () async throws -> Void,
        settings: @escaping () async throws -> Void
    ) -> some View {
        LabeledContent(title) {
            if !checked {
                Text("Checking…").foregroundStyle(.secondary)
            } else if granted {
                Label("Enabled", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
            } else {
                Text("Off").foregroundStyle(.secondary)
                Button("Request Access") { perform(request) }
                Button("Open Settings") { perform(settings) }
            }
        }
    }

    private func perform(_ action: @escaping () async throws -> Void) {
        Task {
            do { try await action() }
            catch { self.error = error.localizedDescription }
        }
    }

    private func clear_preview() {
        if let preview_path { try? FileManager.default.removeItem(atPath: preview_path) }
        preview_path = nil
    }
}
#endif
