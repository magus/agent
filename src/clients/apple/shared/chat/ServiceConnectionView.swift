import CryptoKit
import SwiftUI

struct ServiceConnectionView: View {
    @Bindable var model: ChatModel
    var onboarding = false
    @State private var linked_for_tools = false
    @State private var mode: WorkspaceFlow?

    @State private var workspace = ""
    @State private var admin = true
    @State private var tool = false
    @State private var using_key = false
    @State private var request_id = ""
    @State private var request_expires_at: Double?
    @AppStorage("pending_workspace_request", store: .agent_preferences) private var pending_request: Data?
    @State private var request_by_id: [String: AccessRequest] = [:]
    @State private var recovery = ""
    @State private var saved_connection = ""
    @State private var needs_recovery = false
    @State private var can_clear_offline = false
    @State private var busy = false
    @State private var error: String?
    @State private var access_by_device: [String: Grant] = [:]
    @State private var last_contact_by_device: [String: Double] = [:]
    @State private var name_by_device: [String: String] = [:]
    @State private var existing_link: Reply?
    private let client = Client()

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 20) {
                    if !saved_connection.isEmpty {
                        note("Keep this key private. Anyone with it can grant Admin access to your workspace.")
                        saved_value("Secret key", recovery)
                        primary("I saved my key") {
                            try await model.connect(to: saved_connection)
                            model.sheet = nil
                        }
                    } else if let mode {
                        flow(mode)
                    } else {
                        home
                    }
                    if let error, pending_removal == nil {
                        Text(error).font(.callout).foregroundStyle(.red)
                    }
                    if busy { ProgressView().controlSize(.small) }
                }
                .frame(maxWidth: 480, alignment: .leading)
                .padding(24)
                .frame(maxWidth: .infinity)
            }
            .disabled(busy)
            #if os(iOS)
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(onboarding && mode == nil && saved_connection.isEmpty ? .large : .inline)
            .toolbar {
                if saved_connection.isEmpty {
                    if (mode == nil || mode == .linked || !request_id.isEmpty) && !onboarding {
                        ToolbarItem(placement: .topBarTrailing) { close_button }
                    } else if mode != nil && request_id.isEmpty {
                        ToolbarItem(placement: .topBarLeading) { back_button }
                    }
                }
            }
            #else
            .safeAreaInset(edge: .top, spacing: 0) {
                HStack {
                    if mode != nil && (onboarding || mode != .linked) && request_id.isEmpty && saved_connection.isEmpty { back_button }
                    Text(title).font(.headline)
                    Spacer()
                    if (mode == nil || mode == .linked || !request_id.isEmpty) && !onboarding && saved_connection.isEmpty { close_button }
                }
                .padding(.horizontal, 16)
                .frame(minHeight: 42)
                .overlay(alignment: .bottom) { Divider() }
            }
            #endif
        }
        .onAppear {
            guard let pending_request,
                  let pending = try? JSONDecoder().decode(SavedRequest.self, from: pending_request)
            else { return }
            workspace = pending.workspace
            admin = pending.admin
            tool = pending.tool
            request_expires_at = pending.expires_at
            request_id = pending.id
            mode = .join
        }
        .onChange(of: model.workspace_link_id, initial: true) { _, id in
            guard let id, saved_connection.isEmpty, !busy, request_id.isEmpty else { return }
            reset()
            workspace = id
            mode = .checking
            model.workspace_link_id = nil
        }
        .task(id: mode == nil && saved_connection.isEmpty ? active : nil) {
            guard mode == nil, let active, saved_connection.isEmpty else { return }
            await refresh_requests(active)
        }
        .task(id: request_id) {
            if !request_id.isEmpty { await wait_for_decision(request_id) }
        }
        .sheet(item: $pending_removal) { removal in confirm_removal(removal) }
        #if os(iOS)
        .presentationDetents(mode == .linked ? [.height(260), .large] : [.large])
        .presentationDragIndicator(mode == .linked ? .visible : .hidden)
        #endif
        .interactiveDismissDisabled(!saved_connection.isEmpty || busy)
        #if os(macOS)
        .frame(width: onboarding ? nil : 480, height: onboarding ? nil : 460)
        #endif
    }

    private var title: String {
        saved_connection.isEmpty ? mode?.rawValue ?? "Workspace" : "Save your workspace secret key"
    }

    private var close_button: some View {
        Button { model.sheet = nil } label: {
            Label("Close", systemImage: "xmark")
        }
        .labelStyle(.iconOnly)
        .help("Close")
        .disabled(busy)
    }

    private var back_button: some View {
        Button {
            error = nil
            if using_key {
                using_key = false
                recovery = ""
            } else {
                reset()
            }
        } label: {
            Label("Back", systemImage: "chevron.backward")
        }
        .labelStyle(.iconOnly)
        .help("Back")
        .disabled(busy)
    }

    @ViewBuilder private var home: some View {
        if linked_for_tools {
            Label("Linked for Tool access", systemImage: "checkmark.circle")
        }
        if let active {
            saved_value("Workspace ID", active)
            VStack(alignment: .leading, spacing: 12) {
                if let url = WorkspaceLink.url(for: active) {
                    VStack(alignment: .leading, spacing: 4) {
                        ShareLink(item: url) { Label("Invite device", systemImage: "square.and.arrow.up") }
                        note("An admin must approve the device’s request.")
                    }
                }
                ForEach(request_by_id.keys.sorted(), id: \.self) { id in
                    if let request = request_by_id[id] {
                        VStack(alignment: .leading, spacing: 6) {
                            Text(request.device.name).font(.headline)
                            access_row("Requested access", grant: request.access)
                            countdown(request.expires_at)
                            HStack {
                                Button("Approve") { decide(id, in: active, approve: true) }
                                Button("Deny") { decide(id, in: active, approve: false) }
                            }
                        }
                    }
                }
                route("Linked devices", "desktopcomputer") { load_devices(active) }
                route("Replace secret key", "key") { workspace = active; mode = .rotate }
            }
            Divider()
        }
        ForEach(model.pending_departures, id: \.self) { connection in
            Section("Removal pending") {
                note("Chats cleared here. Waiting for the service to confirm removal.")
                Text(String(connection.split(separator: "/").last ?? "")).textSelection(.enabled)
                if needs_recovery {
                    input("Secret key", prompt: "Enter your saved key", text: $recovery, secure: true)
                }
                Button("Retry removal") { run { try await leave(connection, clear_offline: false) } }
            }
        }
        ForEach(model.service_list.filter { $0.id != model.service_host }) { item in
            Button(item.name) { run { try await model.connect(to: item.id); model.sheet = nil } }
        }
        VStack(spacing: 0) {
            route("Create workspace", "plus") { run { try await issue_key(creating: true) } }
            Divider().padding(.leading, 44)
            route("Link workspace", "link") { mode = .join }
        }
        .padding(.horizontal, 14)
        .background(.quaternary.opacity(0.55), in: RoundedRectangle(cornerRadius: 14))
    }

    @ViewBuilder private func flow(_ mode: WorkspaceFlow) -> some View {
        switch mode {
        case .checking:
            ProgressView()
                .task(id: workspace) {
                    let id = workspace
                    let reply = try? await action(["workspace_action": "link_status", "workspace_id": id])
                    guard !Task.isCancelled, workspace == id, self.mode == .checking else { return }
                    existing_link = reply
                    self.mode = reply?.access == nil ? .join : .linked
                }
        case .linked:
            if let reply = existing_link, let access = reply.access {
                VStack(alignment: .leading, spacing: 6) {
                    Text(model.service_list.first { $0.id == reply.service_id + "/" + workspace }?.name
                         ?? "Workspace " + String(workspace.prefix(8)))
                        .font(.title2.weight(.semibold))
                    Text("This device is already linked.")
                        .foregroundStyle(.secondary)
                }
                access_row("Access", grant: access)
                    .padding(.horizontal, 16)
                    .padding(.vertical, 12)
                    .background(.quaternary.opacity(0.55), in: RoundedRectangle(cornerRadius: 14))
                if access.admin && workspace != active {
                    primary("Open workspace") { try await open_workspace(reply) }
                }
                #if os(macOS)
                if !access.admin || !access.tool {
                    Button("Request additional access") {
                        admin = !access.admin
                        tool = !access.tool
                        self.mode = .join
                    }
                }
                #endif
            }
        case .rotate:
            note("The old key will stop working. Linked devices keep their access.")
            primary("Replace secret key") { try await issue_key(creating: false) }
        case .join:
            if !request_id.isEmpty {
                Text("Waiting for approval").font(.headline)
                countdown(request_expires_at)
                note("On an admin device, open Workspace to review this request.")
                Button("Cancel request", role: .destructive) {
                    run {
                        _ = try await action(["workspace_action": "cancel_link", "workspace_id": workspace, "request_id": request_id])
                        pending_request = nil
                        reset()
                    }
                }
            } else {
                if using_key {
                    input("Secret key", prompt: "Paste secret key", text: $recovery, secure: true)
                } else {
                    input("Workspace link or ID", prompt: "Paste link or ID", text: $workspace)
                }
                VStack(alignment: .leading, spacing: 8) {
                    Text("Access").font(.headline)
                    Toggle("Admin", isOn: $admin)
                    note("Open chats and manage workspace devices.")
                    #if os(macOS)
                    Toggle("Tool", isOn: $tool)
                    note("Run commands, copy files, and use this Mac’s desktop with its permission.")
                    #elseif os(iOS)
                    Toggle("Tool", isOn: .constant(false))
                        .disabled(true)
                    note("Agent has no tools that run on this device.")
                    #endif
                }
                if using_key {
                    primary("Link device") {
                        let reply = try await action(["workspace_action": "link_with_key", "secret_key": recovery.trimmingCharacters(in: .whitespacesAndNewlines), "access": requested_access.value])
                        guard let id = reply.workspace_id else { throw ClientError(message: "Missing workspace ID.") }
                        workspace = id
                        try await finish_link(reply)
                    }
                    .disabled(recovery.isEmpty || !(admin || tool))
                } else {
                    primary("Request access") {
                        guard let id = WorkspaceLink.id(in: workspace) else {
                            throw ClientError(message: "Enter a workspace link or ID.")
                        }
                        workspace = id
                        let reply = try await action(["workspace_action": "begin_link", "workspace_id": id, "access": requested_access.value])
                        if reply.status == "approved" {
                            try await finish_link(reply)
                            return
                        }
                        guard let id = reply.request_id else { throw ClientError(message: "Missing request ID.") }
                        request_expires_at = reply.expires_at
                        let pending = SavedRequest(workspace: workspace, id: id, admin: admin, tool: tool, expires_at: reply.expires_at)
                        pending_request = try JSONEncoder().encode(pending)
                        request_id = id
                    }
                    .disabled(workspace.isEmpty || !(admin || tool))
                    Button("Use a secret key") { using_key = true; error = nil }
                        .buttonStyle(.borderless)
                }
            }
        case .manage:
            if !busy && access_by_device.isEmpty && !model.local_device_id.isEmpty {
                Text("This device").font(.headline)
                remove_button(model.local_device_id, removing: Grant(admin: true, tool: false))
            }
            ForEach(access_by_device.keys.sorted(), id: \.self) { id in
                if let access = access_by_device[id] {
                    VStack(alignment: .leading, spacing: 8) {
                        Text(id == model.local_device_id ? "This device" : device_name(id))
                            .font(.headline)
                        access_row("Access", grant: access)
                        if let last_contact = last_contact_by_device[id] {
                            LabeledContent("Last contact") {
                                Text(Date(timeIntervalSince1970: last_contact), style: .relative)
                            }
                        }
                        DisclosureGroup("Device ID") {
                            Text(id).font(.caption.monospaced()).textSelection(.enabled)
                        }
                        if access.admin { remove_button(id, removing: Grant(admin: true, tool: false)) }
                        if access.tool { remove_button(id, removing: Grant(admin: false, tool: true)) }
                        Divider()
                    }
                }
            }
        }
    }

    private func access_row(_ title: LocalizedStringKey, grant: Grant) -> some View {
        LabeledContent(title) {
            Text(grant.names).foregroundStyle(.primary)
        }
    }

    private func remove_button(_ id: String, removing: Grant) -> some View {
        Button(removing.admin ? "Remove Admin access…" : "Remove Tool access…", role: .destructive) {
            error = nil
            recovery = ""
            needs_recovery = false
            can_clear_offline = false
            pending_removal = Removal(id: id, grant: removing)
        }
    }

    private func confirm_removal(_ removal: Removal) -> some View {
            VStack(alignment: .leading, spacing: 12) {
                Text(removal.grant.admin ? "Remove Admin access?" : "Remove Tool access?").font(.headline)
                Text(removal.id == model.local_device_id ? "This device" : device_name(removal.id))
                Text(removal.grant.admin ? "This device will lose access to chats and workspace settings." : "Agent will stop sending new tools to this device.")
                if removal.grant.admin && access_by_device[removal.id]?.tool == true {
                    Text("Agent can still run approved tools on this device.")
                }
                if removal.grant.admin && (needs_recovery || access_by_device.values.filter(\.admin).count == 1) {
                    input("Secret key", prompt: "Enter your saved key", text: $recovery, secure: true)
                }
                HStack {
                    Button("Cancel") { pending_removal = nil }
                    Button("Remove access", role: .destructive) { run {
                        if removal.id == model.local_device_id && removal.grant.admin {
                            try await leave(model.service_host, clear_offline: false)
                        } else {
                            _ = try await action(["workspace_action":"remove_access","workspace_id":workspace,
                                                  "device_id":removal.id,"access":removal.grant.value,"recovery_key":recovery])
                            reset()
                        }
                        pending_removal = nil
                    } }
                }
                if can_clear_offline {
                    Button("Clear local chats and retry when online", role: .destructive) { run {
                        try await leave(model.service_host, clear_offline: true)
                        pending_removal = nil
                    } }
                }
                if let error { Text(error).font(.callout).foregroundStyle(.red) }
            }.padding()
    }

    @State private var pending_removal: Removal?
    private struct Removal: Identifiable { let id: String; let grant: Grant }

    @ViewBuilder private func countdown(_ timestamp: Double?) -> some View {
        if let timestamp {
            let deadline = Date(timeIntervalSince1970: timestamp)
            HStack {
                Text("Time left")
                Text(timerInterval: Date.distantPast...deadline, countsDown: true, showsHours: false)
                    .monospacedDigit()
                    .fixedSize()
            }
            .font(.subheadline)
            .foregroundStyle(.secondary)
            .accessibilityElement(children: .combine)
        }
    }

    private struct SavedRequest: Codable {
        let workspace: String
        let id: String
        let admin: Bool
        let tool: Bool
        let expires_at: Double?
    }

    private struct AccessRequest: Decodable {
        let device: Device
        let expires_at: Double?
        let access: Grant
    }

    private struct Grant: Decodable {
        let admin: Bool
        let tool: Bool
        var names: String {
            switch (admin, tool) {
            case (true, true): "Admin and Tool"
            case (true, false): "Admin"
            case (false, true): "Tool"
            case (false, false): "None"
            }
        }
        var value: [String: Bool] { ["admin":admin, "tool":tool] }
    }
    private struct Reply: Decodable {
        var service_id: String
        var workspace_id: String?
        var access: Grant?
        var request_id: String?
        var expires_at: Double?
        var request_by_id: [String: AccessRequest]?
        var status: String?
        var access_by_device: [String: Grant]?
        var name_by_device: [String: String]?
        var last_contact_by_device: [String: Double]?
    }

    private var active: String? {
        let parts = model.service_host.split(separator: "/")
        return parts.count == 2 ? String(parts[1]) : nil
    }
    private var requested_access: Grant { Grant(admin: admin, tool: tool) }

    private func decide(_ id: String, in workspace: String, approve: Bool) {
        run {
            _ = try await action(["workspace_action": "decide_link", "request_id": id,
                                  "workspace_id": workspace, "approve": approve])
            request_by_id.removeValue(forKey: id)
        }
    }

    private func refresh_requests(_ workspace: String) async {
        request_by_id = [:]
        while !Task.isCancelled {
            do {
                let reply = try await action(["workspace_action": "pending_links", "workspace_id": workspace])
                try Task.checkCancellation()
                request_by_id = reply.request_by_id ?? [:]
            } catch {
                if Task.isCancelled { return }
                request_by_id = [:]
            }
            try? await Task.sleep(for: .seconds(2))
        }
    }

    private func wait_for_decision(_ id: String) async {
        while !Task.isCancelled {
            do {
                let reply = try await action(["workspace_action": "request_status", "request_id": id, "workspace_id": workspace])
                try Task.checkCancellation()
                switch reply.status {
                case "pending":
                    request_expires_at = reply.expires_at
                case "approved":
                    try await finish_link(reply)
                    pending_request = nil
                    request_id = ""
                    return
                case "expired":
                    let current = try await action(["workspace_action": "link_status", "workspace_id": workspace])
                    try Task.checkCancellation()
                    if let grant = current.access, (!admin || grant.admin) && (!tool || grant.tool) {
                        try await finish_link(current)
                    } else if current.access != nil {
                        existing_link = current
                        mode = .linked
                        error = nil
                    } else {
                        reset()
                    }
                    pending_request = nil
                    request_id = ""
                    return
                case "denied":
                    pending_request = nil
                    request_id = ""
                    error = "An admin denied this request."
                    return
                default: break
                }
            } catch {
                if Task.isCancelled { return }
                self.error = error.localizedDescription
            }
            try? await Task.sleep(for: .seconds(2))
        }
    }

    private func finish_link(_ reply: Reply) async throws {
        #if os(macOS)
        if tool {
            _ = try await action(["workspace_action": "finish_tool_setup", "workspace_id": workspace])
        }
        #endif
        if admin { try await open_workspace(reply) }
        else if onboarding {
            reset()
            linked_for_tools = true
        } else {
            model.sheet = nil
        }
    }

    private func input(_ title: String, prompt: String, text: Binding<String>, secure: Bool = false) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title).font(.subheadline.weight(.medium))
            Group {
                if secure { SecureField(prompt, text: text) }
                else { TextField(prompt, text: text) }
            }
            .textFieldStyle(.roundedBorder)
            .controlSize(.large)
            .autocorrectionDisabled()
            #if os(iOS)
            .textInputAutocapitalization(.never)
            #endif
            .accessibilityLabel(title)
        }
    }

    private func saved_value(_ title: String, _ value: String) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(title).font(.subheadline.weight(.medium))
            HStack(alignment: .top) {
                Text(value).font(.body.monospaced()).textSelection(.enabled)
                if title != "Secret key" {
                    Button {
                        #if os(macOS)
                        NSPasteboard.general.clearContents()
                        NSPasteboard.general.setString(value, forType: .string)
                        #else
                        UIPasteboard.general.string = value
                        #endif
                    } label: {
                        Label("Copy \(title)", systemImage: "document.on.document")
                    }
                    .labelStyle(.iconOnly)
                    .buttonStyle(.borderless)
                    .help("Copy \(title)")
                }
            }
        }
    }

    private func note(_ text: String) -> some View {
        Text(text).font(.footnote).foregroundStyle(.secondary).fixedSize(horizontal: false, vertical: true)
    }

    private func primary(_ title: String, action: @escaping @MainActor () async throws -> Void) -> some View {
        Button(title) { run(action) }
            #if os(macOS)
            .buttonStyle(WorkspacePrimaryButton())
            #else
            .buttonStyle(.borderedProminent)
            .tint(.blue)
            .controlSize(.large)
            #endif
    }

    private func route(_ title: String, _ icon: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack {
                Image(systemName: icon)
                    .foregroundStyle(.tint)
                    .frame(width: 24)
                    .accessibilityHidden(true)
                Text(title)
                Spacer()
                Image(systemName: "chevron.forward").font(.caption).foregroundStyle(.secondary)
            }
            .frame(minHeight: 44)
            .contentShape(Rectangle())
        }.buttonStyle(.plain)
    }

    private func load_devices(_ active: String) {
        run {
            workspace = active
            mode = .manage
            access_by_device = [:]
            let reply = try await action(["workspace_action":"access","workspace_id":active])
            access_by_device = reply.access_by_device ?? [:]
            name_by_device = reply.name_by_device ?? [:]
            last_contact_by_device = reply.last_contact_by_device ?? [:]
        }
    }

    private func device_name(_ id: String) -> String { model.device_list.first { $0.id == id }?.name ?? name_by_device[id] ?? "Linked device" }
    private func reset() { mode = nil; using_key = false; admin = true; tool = false; request_id = ""; recovery = ""; workspace = ""; error = nil; needs_recovery = false; can_clear_offline = false }
    private func run(_ body: @escaping @MainActor () async throws -> Void) {
        guard !busy else { return }
        busy = true
        error = nil
        Task {
            defer { busy = false }
            do { try await body() } catch {
                self.error = error.localizedDescription
            }
        }
    }
    private func action(_ request: [String:Any]) async throws -> Reply {
        try await client.request(["action":"workspace","request":request], as: Reply.self)
    }
    private func leave(_ connection: String, clear_offline: Bool) async throws {
        struct LeaveReply: Decodable { var offline: Bool? }
        can_clear_offline = false
        do {
            let reply = try await client.request([
                "action": "leave_workspace",
                "connection": connection,
                "clear_offline": clear_offline,
                "recovery_key": recovery,
            ], as: LeaveReply.self)
            if reply.offline == true {
                can_clear_offline = true
                throw ClientError(message: "The workspace service is offline.")
            }
        } catch {
            if error.localizedDescription.contains("last admin") { needs_recovery = true }
            throw error
        }
        reset()
        await model.refresh()
        if !model.service_host.isEmpty { model.sheet = nil }
    }
    private func open_workspace(_ reply: Reply) async throws {
        try await model.connect(to: reply.service_id + "/" + workspace)
        model.sheet = nil
    }
    private func issue_key(creating: Bool) async throws {
        if creating && workspace.isEmpty { workspace = UUID().uuidString.lowercased() }
        if recovery.isEmpty { recovery = UUID().uuidString + UUID().uuidString }
        let digest = SHA256.hash(data: Data(recovery.utf8)).map { String(format: "%02x", $0) }.joined()
        let request = ["workspace_action":creating ? "create" : "rotate",
                       "workspace_id":workspace,"recovery_verifier":digest]
        let reply = try await action(request)
        saved_connection = reply.service_id + "/" + workspace
    }
}

#if os(macOS)
private struct WorkspacePrimaryButton: ButtonStyle {
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .font(.body.weight(.medium))
            .padding(.horizontal, 16)
            .padding(.vertical, 7)
            .foregroundStyle(enabled ? Color.white : Color.secondary)
            .background(enabled ? Color.blue : Color.secondary.opacity(0.15), in: Capsule())
            .opacity(configuration.isPressed ? 0.75 : 1)
    }
}
#endif

private enum WorkspaceFlow: String {
    case checking = "Workspace"
    case linked = "Workspace invitation"
    case join = "Link workspace"
    case rotate = "Replace secret key"
    case manage = "Linked devices"
}

enum WorkspaceLink {
    static func url(for id: String) -> URL? {
        guard let uuid = UUID(uuidString: id) else { return nil }
        return URL(string: "agent-workspace://link/" + uuid.uuidString.lowercased())
    }

    static func id(in input: String) -> String? {
        let text = input.trimmingCharacters(in: .whitespacesAndNewlines)
        if let uuid = UUID(uuidString: text) { return uuid.uuidString.lowercased() }
        guard let url = URLComponents(string: text),
              url.scheme?.lowercased() == "agent-workspace", url.host?.lowercased() == "link",
              url.user == nil, url.password == nil, url.port == nil, url.query == nil,
              url.fragment == nil, url.path.first == "/" else { return nil }
        return UUID(uuidString: String(url.path.dropFirst()))?.uuidString.lowercased()
    }
}
