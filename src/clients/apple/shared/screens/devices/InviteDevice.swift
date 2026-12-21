import SwiftUI

struct InviteDevice: View {
    let requests: DeviceRequests
    let workspace_name: String

    @Environment(\.dismiss) private var dismiss
    @Environment(ToastPresenter.self) private var toast
    @State private var access = DeviceAccess(admin: false, tool: true)
    @State private var invite: Invite?
    @State private var copied_at: Date?

    private struct Invite {
        let access: DeviceAccess
        let url: URL
    }

    var body: some View {
        WorkspaceSheet(cancel: { dismiss() }) {
            Text("Invite to \(workspace_name)")
                .font(.title2.weight(.semibold))
                .accessibilityAddTraits(.isHeader)
                .fixedSize(horizontal: false, vertical: true)

            DeviceAccessOptions(access: $access)

            Group {
                if let invite, invite.access == access {
                    InviteCode(url: invite.url)
                        .frame(width: 205, height: 205)
                        .frame(maxWidth: .infinity)
                    CopyField(kind: .invite, value: invite.url.absoluteString, copied_at: $copied_at)
                } else {
                    ProgressView()
                        .frame(maxWidth: .infinity, minHeight: 269)
                }
            }
        }
        .task(id: access) { await load_invite(for: access) }
    }

    private func load_invite(for offered: DeviceAccess) async {
        guard offered != invite?.access else { return }
        toast.dismiss()
        copied_at = nil
        let url = await requests.invite(offered)
        guard !Task.isCancelled, offered == access else { return }
        guard let url else {
            if let invite {
                access = invite.access
            } else {
                dismiss()
            }
            toast.show("Failed to create invite", kind: .error)
            return
        }
        invite = Invite(access: offered, url: url)
    }
}
