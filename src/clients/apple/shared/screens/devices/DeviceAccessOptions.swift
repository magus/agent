import SwiftUI

struct DeviceAccessOptions: View {
    @Binding var access: DeviceAccess

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            option(.admin, enabled: $access.admin)
            option(.tool, enabled: $access.tool)
        }
    }

    private func option(_ role: DeviceRole, enabled: Binding<Bool>) -> some View {
        VStack(alignment: .leading, spacing: 0) {
            Toggle(isOn: enabled) {
                Text(role.title)
                    .font(.headline)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .toggleStyle(.switch)
            .accessibilityLabel(role.title)
            .help(role.explanation)
            .frame(minHeight: 44)

            Text(role.explanation)
                .font(.subheadline)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}

struct DeviceBadges: View {
    let access: DeviceAccess

    var body: some View {
        if access.admin || access.tool {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 6) { badges }
                VStack(alignment: .leading, spacing: 6) { badges }
            }
        }
    }

    @ViewBuilder private var badges: some View {
        if access.admin { DeviceRole.admin.badge }
        if access.tool { DeviceRole.tool.badge }
    }
}

private enum DeviceRole {
    case admin, tool

    var title: LocalizedStringKey {
        self == .admin ? "Admin" : "Tool"
    }

    var explanation: LocalizedStringKey {
        switch self {
        case .admin: "Manage workspace devices and clients."
        case .tool: "Let clients run commands, copy files, and use the desktop."
        }
    }

    var badge: some View {
        Text(title)
            .font(.caption.weight(.semibold))
            .fixedSize()
            .padding(.horizontal, 10)
            .padding(.vertical, 5)
            .background(.quaternary, in: Capsule())
            .help(explanation)
    }
}
