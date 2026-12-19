import ServiceManagement
import SwiftUI

struct MacSettings: View {
    @Environment(\.appearsActive) private var appears_active
    @Environment(\.dismiss) private var dismiss
    @Environment(ToastPresenter.self) private var toast
    @State private var open_at_login = SMAppService.mainApp.status == .enabled
    @State private var permissions: ComputerPermissions?
    @State private var check_failed = false

    var body: some View {
        let login = Binding(get: { open_at_login }, set: set_open_at_login)

        VStack(alignment: .leading, spacing: 20) {
            HStack {
                Text("Settings")
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
                Spacer()
                Button("Close", systemImage: "xmark") { dismiss() }
                    .labelStyle(.iconOnly)
                    .buttonBorderShape(.circle)
                    .buttonStyle(.bordered)
                    .controlSize(.large)
                    .keyboardShortcut(.cancelAction)
            }

            Toggle(isOn: login) {
                Text("Open at login")
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .toggleStyle(.switch)

            VStack(alignment: .leading, spacing: 8) {
                Text("Computer Use")
                    .font(.headline)
                    .accessibilityAddTraits(.isHeader)
                permission_list
            }
        }
        .padding(24)
        .frame(width: 420)
        .fixedSize(horizontal: false, vertical: true)
        .background { OutsideSheetClick { dismiss() } }
        .task(id: appears_active) {
            guard appears_active else { return }
            open_at_login = SMAppService.mainApp.status == .enabled

            let current = try? await ComputerPermissions.read()
            guard !Task.isCancelled else { return }
            permissions = current
            check_failed = current == nil
        }
    }

    private var permission_list: some View {
        VStack(spacing: 0) {
            permission_row(
                "Accessibility",
                allowed: permissions?.accessibility,
                pane: .accessibility
            )
            Divider()
            permission_row(
                "Screen Recording",
                allowed: permissions?.screen_recording,
                pane: .screen_recording
            )
        }
        .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))
    }

    private func set_open_at_login(_ enabled: Bool) {
        let app = SMAppService.mainApp
        do {
            if enabled {
                // A fresh install can return .notFound before the first registration.
                if app.status != .requiresApproval { try app.register() }
            } else {
                try app.unregister()
            }
        } catch {
            NSLog("Login item update failed: %@", error.localizedDescription)
        }

        let status = app.status
        open_at_login = status == .enabled
        if enabled && status == .requiresApproval {
            SMAppService.openSystemSettingsLoginItems()
        } else if open_at_login != enabled {
            toast.show("Couldn’t change Open at login", kind: .error)
        }
    }

    private func permission_row(
        _ name: String,
        allowed: Bool?,
        pane: ComputerPermissions.Pane
    ) -> some View {
        let status = permission_status(allowed)

        return Button {
            Task {
                do {
                    try await ComputerPermissions.open(pane)
                } catch {
                    toast.show("Couldn’t open System Settings", kind: .error)
                }
            }
        } label: {
            HStack {
                Text(name)
                Spacer()
                Text(status)
                    .foregroundStyle(.secondary)
                Image(systemName: "arrow.up.right")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                    .accessibilityHidden(true)
            }
            .padding(.horizontal, 12)
            .frame(minHeight: 44)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text(name))
        .accessibilityValue(Text(status))
        .accessibilityHint("Opens System Settings")
    }

    private func permission_status(_ allowed: Bool?) -> String {
        guard let allowed else { return check_failed ? "Unavailable" : "Checking…" }
        return allowed ? "Allowed" : "Not allowed"
    }
}
