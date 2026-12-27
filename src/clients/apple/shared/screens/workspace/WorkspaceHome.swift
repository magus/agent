import SwiftUI

struct WorkspaceHome: View {
    let workspace: WorkspaceState
    let connected: Bool
    let switch_workspace: () -> Void
    let devices: () -> Void
    let clients: () -> Void
    let settings: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                Button(action: switch_workspace) {
                    HStack(spacing: 8) {
                        Text(workspace.name)
                            .font(.largeTitle.bold())
                            .multilineTextAlignment(.leading)
                        Image(systemName: "chevron.down")
                            .font(.headline)
                            .foregroundStyle(.secondary)
                    }
                }
                .buttonStyle(.plain)
                .accessibilityLabel("\(workspace.name), switch workspace")
                .accessibilityAddTraits(.isHeader)

                if workspace.admin {
                    VStack(spacing: 12) {
                        ActionButton("Devices", action: devices)
                        ActionButton("Clients", action: clients)
                        ActionButton("Settings", action: settings)
                    }
                } else {
                    HStack(alignment: .firstTextBaseline, spacing: 12) {
                        Image(systemName: "circle.fill")
                            .font(.caption2)
                            .foregroundStyle(connected ? Color.green : Color.secondary)
                            .accessibilityHidden(true)
                        VStack(alignment: .leading, spacing: 4) {
                            Text(workspace.device_name).font(.headline)
                            Text(connected ? "Connected" : "Offline")
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                        if workspace.tool {
                            Text("Tool")
                                .font(.caption.weight(.semibold))
                                .padding(.horizontal, 10)
                                .padding(.vertical, 5)
                                .background(.quaternary, in: Capsule())
                        }
                    }
                    .accessibilityElement(children: .combine)
                }
            }
            .frame(maxWidth: 480, alignment: .leading)
            .padding(24)
            .frame(maxWidth: .infinity)
        }
        .background { AppBackground() }
    }
}
