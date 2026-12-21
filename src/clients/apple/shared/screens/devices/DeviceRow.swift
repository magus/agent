import SwiftUI

struct DeviceRow: View {
    let member: DeviceList.Member
    @Binding var editing_id: String?
    let save: (DeviceEdit) -> Void

    @State private var draft: DeviceEdit
    @FocusState private var focused: Bool
    @Environment(\.colorScheme) private var color_scheme

    init(
        member: DeviceList.Member,
        editing_id: Binding<String?>,
        save: @escaping (DeviceEdit) -> Void
    ) {
        self.member = member
        _editing_id = editing_id
        self.save = save
        _draft = State(initialValue: DeviceEdit(member))
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            header

            if editing {
                DeviceAccessOptions(access: $draft.updated.access)
                    .padding(.top, 12)
                    .transition(.opacity.combined(with: .offset(y: -5)))
            }
        }
        // Keep controls inside the row without cutting off the field outline or switch edges.
        .clipShape(.rect.inset(by: -8))
        .padding(.vertical, 12)
        #if os(macOS)
        // Selecting the name during expansion stalls the first frames on Mac.
        .transaction(value: editing) { transaction in
            guard editing else { return }

            transaction.addAnimationCompletion {
                if editing { focused = true }
            }
        }
        #endif
    }

    private var editing: Bool { editing_id == member.id }

    private var header: some View {
        HStack(spacing: 8) {
            DeviceSummary(
                name: member.details.name,
                symbol: member.connected ? "circle.fill" : "circle.slash",
                connected: member.connected,
                access: member.details.access,
                editor: editor
            ) {
                status.foregroundStyle(.secondary)
            }
            .accessibilityElement(children: editing ? .contain : .combine)
            .contentShape(.rect)
            .gesture(TapGesture().onEnded { editing_id = nil }, isEnabled: !editing)

            edit_button
        }
        .animation(.interaction, value: editing)
    }

    private var editor: DeviceNameField? {
        guard editing else { return nil }
        return DeviceNameField(name: $draft.updated.name, focused: $focused, submit: submit)
    }

    private var edit_button: some View {
        let highlight = editing && draft.valid && draft.changed
        let contrasting_color = color_scheme == .dark ? Color.black : Color.white

        return Button {
            if editing {
                submit()
            } else {
                draft = DeviceEdit(member)
                editing_id = member.id
            }
        } label: {
            ZStack {
                DeviceIcon("pencil").opacity(editing ? 0 : 1)
                DeviceIcon("checkmark").opacity(editing ? 1 : 0)
            }
            .foregroundStyle(highlight ? contrasting_color : Color.primary)
            .background {
                Circle().fill(.primary).frame(width: 32, height: 32)
                    .opacity(highlight ? 1 : 0)
            }
            .animation(.interaction, value: highlight)
        }
        .buttonStyle(.plain)
        .disabled(editing && !draft.valid)
        .accessibilityLabel(editing ? "Save changes" : "Edit device")
        .accessibilityValue(member.details.name)
        .accessibilityIdentifier(editing ? "save-\(member.id)" : "edit-\(member.id)")
        .help(editing ? "Save changes" : "Edit device")
    }

    @ViewBuilder private var status: some View {
        if member.this_device {
            Text("This device")
        } else if member.connected {
            Text("Connected")
        } else if let date = member.last_seen {
            Text("Offline · last seen \(date.formatted(.relative(presentation: .numeric)))")
        } else {
            Text("Offline")
        }
    }

    private func submit() {
        guard draft.valid else { return }
        focused = false
        save(draft)
    }
}
