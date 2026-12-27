import SwiftUI

struct Clients: View {
    let workspace: WorkspaceState
    let back: () -> Void

    var body: some View {
        WorkspacePage(
            title: "Clients",
            add_label: "New client",
            can_add: workspace.clients != nil,
            // Opens New client, screen 10.
            add: {},
            back: back
        ) { scroll }
        .refreshes(
            failure: "Failed to load clients",
            loaded: { workspace.clients != nil },
            load: workspace.refresh_clients,
            back: back
        )
    }

    private var scroll: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 0) {
                if let list = workspace.clients {
                    rows(list)
                } else {
                    ClientListSkeleton()
                }
            }
            .animation(.interaction, value: workspace.clients == nil)
            .frame(maxWidth: 540, alignment: .leading)
            .padding(.horizontal, 24)
            .padding(.vertical, 12)
            .frame(maxWidth: .infinity)
        }
    }

    @ViewBuilder private func rows(_ list: ClientList) -> some View {
        if list.client_by_id.isEmpty {
            Text("No clients").foregroundStyle(.secondary)
        } else {
            // An expired request returns to Unpaired even if the service is unreachable.
            TimelineView(.periodic(from: .now, by: 1)) { clock in
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(list.entries(at: clock.date)) { entry in
                        // Opens Client details, screen 11.
                        Button {} label: {
                            ClientRow(name: entry.name, status: entry.status(at: clock.date))
                        }
                        .buttonStyle(.plain)
                        Divider()
                    }
                }
            }
        }
    }
}
