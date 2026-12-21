import SwiftUI

struct WorkspaceSettings: View {
    let workspace: WorkspaceMembership
    let renamed: (String) -> Void

    @Environment(\.dismiss) private var dismiss
    @Environment(ToastPresenter.self) private var toast
    @State private var name: String
    @State private var draft = ""
    @State private var editing = false
    @State private var saving = false
    @State private var proposed_key: SecretKey?
    @FocusState private var focused: Bool

    init(workspace: WorkspaceMembership, renamed: @escaping (String) -> Void) {
        self.workspace = workspace
        self.renamed = renamed
        _name = State(initialValue: workspace.name)
    }

    var body: some View {
        WorkspaceSheet(saving: saving, cancel: cancel, dismiss_keyboard: { focused = false }) {
            if let proposed_key {
                ReplaceSecretKey(
                    workspace_id: workspace.id,
                    key: proposed_key,
                    saving: $saving,
                    cancel: cancel,
                    replaced: { dismiss() }
                )
            } else {
                Text("Settings")
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)

                VStack(alignment: .leading, spacing: 8) {
                    Text("Name")
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                    name_row
                }

                ActionButton("Replace secret key") {
                    toast.dismiss()
                    proposed_key = SecretKey()
                }
                .disabled(editing)
            }
        }
        .onChange(of: workspace.name) {
            if !editing { name = workspace.name }
        }
    }

    private var trimmed: String {
        draft.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    private var valid: Bool {
        !trimmed.isEmpty && trimmed.unicodeScalars.count <= 64
            && !trimmed.unicodeScalars.contains { $0.properties.generalCategory == .control }
    }

    private var name_row: some View {
        HStack(spacing: 8) {
            if editing {
                TextField("Workspace name", text: $draft)
                    .textFieldStyle(.plain)
                    .focused($focused)
                    .task {
                        // Let the sheet install the text field before requesting keyboard focus.
                        await Task.yield()
                        focused = true
                    }
                    .submitLabel(.done)
                    .onSubmit(save)
            } else {
                Text(verbatim: name)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .fixedSize(horizontal: false, vertical: true)
            }

            Button {
                if editing {
                    save()
                } else {
                    draft = name
                    editing = true
                }
            } label: {
                Image(systemName: editing ? "checkmark" : "pencil")
                    .frame(width: 44, height: 44)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(editing ? "Save name" : "Edit workspace name")
            .disabled(editing && !valid)
        }
        .disabled(saving)
        .padding(.leading, 12)
        .padding(.trailing, 2)
        .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))
    }

    private func cancel() {
        guard !saving else { return }
        if proposed_key != nil {
            proposed_key = nil
        } else {
            dismiss()
        }
    }

    private func save() {
        guard editing, valid, !saving else { return }
        let new_name = trimmed
        toast.dismiss()
        guard new_name != name else {
            editing = false
            return
        }

        saving = true
        Task {
            defer { saving = false }
            struct Reply: Decodable { let name: String }
            let reply: Reply? = await workspace_request([
                "action": "rename_workspace",
                "workspace_id": workspace.id,
                "workspace_name": new_name,
            ])
            guard let reply else {
                toast.show("Failed to rename workspace", kind: .error)
                return
            }
            name = reply.name
            editing = false
            renamed(reply.name)
        }
    }
}
