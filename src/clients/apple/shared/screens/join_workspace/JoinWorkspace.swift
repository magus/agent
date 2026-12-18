import SwiftUI

struct JoinWorkspace: View {
    let shows_back: Bool
    let back: () -> Void
    let joined: () -> Void

    @Environment(ToastPresenter.self) private var toast
    @State private var input: String
    @State private var using_key = false
    @State private var preview: Preview = .empty
    @State private var submitting = false
    @FocusState private var editing: Bool
    #if os(iOS)
    @State private var sheet_height: CGFloat?
    #endif

    init(
        invite: String,
        shows_back: Bool,
        back: @escaping () -> Void,
        joined: @escaping () -> Void
    ) {
        self.shows_back = shows_back
        _input = State(initialValue: invite)
        self.back = back
        self.joined = joined
    }

    var body: some View {
        Group {
            #if os(iOS)
            ScrollView {
                form
                    .padding(.top, 8)
                    .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { sheet_height = $0 }
            }
            .scrollBounceBehavior(.basedOnSize)
            .presentationDetents([sheet_height.map { .height($0) } ?? .medium])
            #else
            form
                .frame(width: 420)
                .fixedSize(horizontal: false, vertical: true)
                .onExitCommand { if !submitting { back() } }
                .background { OutsideSheetClick { if !submitting { back() } } }
            #endif
        }
        .interactiveDismissDisabled(submitting)
        .task(id: Lookup(input: input, using_key: using_key, waiting_for_key: waiting_for_key)) {
            await look_up()
        }
    }

    private var form: some View {
        VStack(alignment: .leading, spacing: 16) {
            if shows_back {
                HStack(spacing: 12) {
                    SheetBackButton(action: back)
                        .disabled(submitting)
                    heading
                }
            } else {
                heading
            }
            if verified_grant == nil {
                credential_field
                    .padding(.vertical, 8)
            } else {
                Text(using_key ? "This device can join without approval." : "A workspace admin needs to approve your request.")
                    .font(.body)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(.bottom, 8)
            }
            if case .loading = preview { ProgressView() }
            actions
        }
        .padding(24)
    }

    private var credential_field: some View {
        let label: LocalizedStringKey = using_key ? "Secret key" : "Invite link"
        return VStack(alignment: .leading, spacing: 8) {
            Text(label)
                .font(.subheadline)
                .foregroundStyle(.secondary)
            Group {
                if using_key {
                    SecureField("Paste secret key", text: $input)
                        #if os(iOS)
                        .foregroundStyle(editing || input.isEmpty ? Color.primary : Color.clear)
                        .overlay(alignment: .leading) {
                            if !editing && !input.isEmpty {
                                Text(verbatim: String(repeating: "•", count: min(input.count, 32)))
                                    .lineLimit(1)
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                    .foregroundStyle(.primary)
                                    .allowsHitTesting(false)
                                    .accessibilityHidden(true)
                            }
                        }
                        #endif
                } else {
                    TextField("Paste invite link", text: $input)
                        #if os(iOS)
                        .keyboardType(.URL)
                        #endif
                }
            }
            .textFieldStyle(.plain)
            .autocorrectionDisabled()
            #if os(iOS)
            .textInputAutocapitalization(.never)
            #endif
            .focused($editing)
            .onSubmit { editing = false }
            .accessibilityLabel(Text(label))
            .padding(.horizontal, 12)
            .frame(minHeight: 48)
            .background(.quaternary, in: RoundedRectangle(cornerRadius: 12))
            .disabled(submitting)
        }
    }

    private var title: String {
        guard let grant = verified_grant else { return "Join workspace" }
        return "Join \(grant.name)"
    }

    private var heading: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(verbatim: title)
                .font(.title2.weight(.semibold))
                .accessibilityAddTraits(.isHeader)

            if let grant = verified_grant, grant.admin || grant.tool {
                HStack(spacing: 6) {
                    if grant.admin { badge("Admin") }
                    if grant.tool { badge("Tool") }
                }
            }
        }
    }

    private func badge(_ role: LocalizedStringKey) -> some View {
        Text(role).font(.caption.weight(.medium))
            .padding(.horizontal, 10).padding(.vertical, 2)
            .background(.quaternary, in: Capsule())
    }

    private var actions: some View {
        VStack(spacing: 12) {
            ActionButton(using_key ? "Link device" : "Request access", prominent: true, working: submitting) {
                submit()
            }
            .disabled(submitting || !can_join)

            if verified_grant == nil {
                Button(using_key ? "Use an invite" : "Use a secret key") {
                    input = ""
                    preview = .empty
                    using_key.toggle()
                }
                .buttonStyle(.plain)
                .frame(minHeight: 44)
                .disabled(submitting)
            }
        }
    }

    private var credential: JoinCredential? {
        let value = input.trimmingCharacters(in: .whitespacesAndNewlines)
        if using_key { return value.isEmpty ? nil : .key(value) }
        guard let url = URL(string: value), let id = JoinCredential.invite_id(url) else { return nil }
        return .invite(id)
    }

    private var verified_grant: JoinCredential.Grant? {
        guard case let .ready(checked, grant) = preview, checked == credential else { return nil }
        return grant
    }

    private var waiting_for_key: Bool {
        using_key && input.utf8.count != 22
    }

    private var can_join: Bool {
        verified_grant != nil
    }

    private func look_up() async {
        guard verified_grant == nil else { return }
        preview = .empty
        guard !input.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        // Only complete keys can resolve to a workspace.
        if waiting_for_key { return }
        try? await Task.sleep(for: .milliseconds(350))
        guard !Task.isCancelled else { return }
        guard let credential else { return }

        preview = .loading
        let reply = await credential.preview()
        guard !Task.isCancelled else { return }
        if let reply {
            if let grant = reply.workspace {
                editing = false
                preview = .ready(credential, grant)
            } else {
                preview = .empty
            }
        } else {
            editing = false
            preview = .empty
            toast.show("Failed to load workspace", kind: .error)
        }
    }

    private func submit() {
        guard let credential, can_join, !submitting else { return }
        toast.dismiss()
        submitting = true
        editing = false

        Task {
            if await credential.join() != nil {
                joined()
            } else {
                submitting = false
                toast.show(using_key ? "Failed to link device" : "Failed to request access", kind: .error)
            }
        }
    }

    private struct Lookup: Equatable {
        let input: String
        let using_key: Bool
        let waiting_for_key: Bool
    }

    private enum Preview {
        case empty, loading
        case ready(JoinCredential, JoinCredential.Grant)
    }
}
