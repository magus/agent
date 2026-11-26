import SwiftUI

struct ChatView: View {
    @Bindable var model: ChatModel
    @State private var expanded_id_set: Set<String> = []
    @FocusState private var composer_focused: Bool
    @State private var composer_height: CGFloat = 46
    @State private var search = ""
    @FocusState private var search_focused: Bool
    @State private var column_visibility = NavigationSplitViewVisibility.automatic
    #if os(macOS)
    @Environment(\.openWindow) private var open_window
    #endif

    var body: some View {
        Group {
            if !model.initialized, let error = model.error {
                StartupErrorView(message: error) {
                    Task { await start_chat() }
                }
            } else {
                chat
                    .id(model.connection_revision)
            }
        }
        .onChange(of: model.connection_revision) {
            search = ""
            expanded_id_set = []
        }
        .error_toast(model.initialized ? model.error : nil)
        .task { await start_chat() }
    }

    private func start_chat() async {
        await model.run()
        guard model.initialized else { return }
        #if os(macOS)
        switch CommandLine.arguments.dropFirst().first {
        case "--setup": open_window(id: "desktop-permissions")
        case "--devices": model.sheet = .devices
        case "--chatgpt": model.sheet = .chatgpt
        default: break
        }
        #endif
    }

    private var chat: some View {
        NavigationSplitView(columnVisibility: $column_visibility) {
            List(selection: Binding(
                get: { Optional(model.conversation.id) },
                set: { id in
                    if let id { Task { await model.select(id) } }
                }
            )) {
                ForEach(visible_conversations) { conversation in
                    NavigationLink(value: conversation.id) {
                        Text(conversation.title)
                    }
                }
            }
            .overlay {
                if !search.isEmpty && visible_conversations.isEmpty {
                    ContentUnavailableView.search(text: search)
                }
            }
            #if os(macOS)
            .searchable(text: $search, placement: .sidebar, prompt: "Search titles")
            .searchFocused($search_focused)
            .onChange(of: model.find_request) {
                // Show a hidden sidebar first; the field can take focus once it is on screen.
                if column_visibility == .detailOnly {
                    column_visibility = .all
                    Task {
                        try? await Task.sleep(for: .milliseconds(300))
                        search_focused = true
                    }
                } else {
                    search_focused = true
                }
            }
            #else
            .searchable(text: $search, prompt: "Search titles")
            #endif
            .navigationTitle("Conversations")
            #if os(iOS)
            .toolbar {
                // Same order as the conversation's toolbar, so each button stays in place.
                ToolbarItem(placement: .primaryAction) { new_conversation_button }
                ToolbarItem(placement: .primaryAction) { settings_menu }
            }
            #else
            // Wide enough that typical titles aren't cut to "Conversation 0…".
            .navigationSplitViewColumnWidth(min: 200, ideal: 260, max: 400)
            #endif
        } detail: {
            VStack(spacing: 0) {
                if !model.device_list.isEmpty {
                    // A plain row when the chips fit; a scroll view only when they don't. Inside a
                    // horizontal ScrollView, macOS exposed only some chips to accessibility.
                    ViewThatFits(in: .horizontal) {
                        device_chips
                        ScrollView(.horizontal) { device_chips }
                    }
                    // Starts where the conversation column starts, like the composer below.
                    .frame(maxWidth: 900, alignment: .leading)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 8)
                    .onAppear { model.showing_device_chips = true }
                    .onDisappear { model.showing_device_chips = false }
                }
                if let reason = model.local_computer_unavailable,
                   model.enabled_device_list.contains(where: { $0.id == model.local_device_id }) {
                    computer_unavailable_banner(reason)
                }
                ConversationScrollView(sent_message_id: model.pending_entry?.message_id) {
                    VStack(alignment: .leading, spacing: 20) {
                        ForEach(Array(model.conversation.entry_list.enumerated()), id: \.offset) { index, entry in
                            message(entry, index: index, active: model.running && index == model.conversation.entry_list.count - 1)
                        }
                        if let pending = model.pending_entry {
                            message(pending)
                            if let failure = model.pending_failure {
                                HStack {
                                    Text(failure).foregroundStyle(.secondary)
                                    Button("Retry") { model.retry_pending() }.disabled(model.sending)
                                }.font(.caption)
                            }
                        }
                        if (model.sending || model.running) && !model.conversation.has_pending_tools
                            && !(model.running && model.conversation.entry_list.last?.role == "Agent") {
                            HStack(spacing: 8) {
                                ProgressView().controlSize(.small)
                                Text("Thinking").foregroundStyle(.secondary)
                            }
                        }
                        if let error = model.conversation_error {
                            Label(error, systemImage: "exclamationmark.circle")
                                .foregroundStyle(.red)
                                .textSelection(.enabled)
                        }
                        if !model.notice.isEmpty {
                            Text(model.notice)
                                .foregroundStyle(.secondary)
                                .textSelection(.enabled)
                        }
                        if model.conversation.has_pending_tools && !model.running {
                            Button("Retrieve results") {
                                model.perform_conversation_action("retrieve")
                            }
                        }
                        Color.clear.frame(height: 1).id("latest-message")
                    }
                    .scrollTargetLayout()
                    .padding(20)
                    .frame(maxWidth: 900)
                    .frame(maxWidth: .infinity)
                }
                .id(model.service_host + "/" + model.conversation.id)
                .overlay { if model.conversation_error == nil { empty_state } }
                // Nothing can be sent before a service is connected; the empty state offers Connect.
                if !model.service_host.isEmpty { composer }
            }
            .navigationTitle(conversation_title)
            #if os(iOS)
            .navigationBarTitleDisplayMode(.inline)
            // A new conversation opens ready to type. The Mac composer takes any typed key already.
            .onChange(of: model.creating) { was_creating, creating in
                if was_creating && !creating && model.conversation.entry_list.isEmpty && model.error == nil {
                    composer_focused = true
                }
            }
            #endif
            .toolbar {
                ToolbarItem(placement: .primaryAction) { new_conversation_button }
                ToolbarItem(placement: .primaryAction) { settings_menu }
            }
        }
        .sheet(item: $model.sheet) { sheet in
            switch sheet {
            case .connection: ServiceConnectionView(model: model)
            case .settings: ConversationSettingsView(model: model)
            case .devices: DevicesView()
            case .chatgpt:
                if model.service_host.isEmpty { ServiceConnectionView(model: model) }
                else { ChatGPTView(service: model.service_host) }
            case .conversation_json:
                ConversationJSONView(id: model.conversation.id)
            }
        }
    }

    private var visible_conversations: [ConversationRecord] {
        let query = search.trimmingCharacters(in: .whitespaces)
        guard !query.isEmpty else { return model.conversation_list }
        return model.conversation_list.filter { $0.title.localizedStandardContains(query) }
    }

    private var conversation_title: String {
        model.conversation_list.first { $0.id == model.conversation.id }?.title ?? ""
    }

    private var device_chips: some View {
        HStack {
            ForEach(model.device_list) { device in
                let enabled = model.enabled_device_list.contains(device)
                Button {
                    Task { await model.toggle_device(device) }
                } label: {
                    HStack(spacing: 4) {
                        if enabled {
                            Image(systemName: "checkmark").fontWeight(.semibold)
                        }
                        Text(device.name)
                        if computer_unavailable(device) != nil {
                            Image(systemName: "exclamationmark.triangle.fill")
                                .foregroundStyle(.orange)
                        }
                    }
                    .font(.caption)
                    .padding(.horizontal, 10).padding(.vertical, 6)
                    .background(.quaternary, in: Capsule())
                    // Dimmed but readable: the checkmark shows state, and an off chip is still a control.
                    .opacity(enabled ? 1 : 0.6)
                }
                .buttonStyle(.plain)
                .disabled(model.saving_devices || model.conversation.id.isEmpty)
                .accessibilityValue(enabled ? "Enabled" : "Disabled")
                .accessibilityHint(computer_unavailable(device) ?? "")
                .help(computer_unavailable(device) ?? "")
            }
        }
        .padding(.horizontal)
    }

    private var new_conversation_button: some View {
        Button("New conversation", systemImage: "square.and.pencil") {
            Task { await model.create() }
        }
        .help("New conversation")
        .disabled(!model.initialized || model.service_host.isEmpty || model.creating)
    }

    private var settings_menu: some View {
        Menu {
            if !model.service_list.isEmpty {
                Section("Service") {
                    ForEach(model.service_list) { service in
                        Button {
                            Task { await model.perform(["action": "connect", "host": service.id]) }
                        } label: {
                            if service.id == model.service_host {
                                Label(service.name, systemImage: "checkmark")
                            } else {
                                Text(service.name)
                            }
                        }
                    }
                }
            }
            Button("Connect to service…") { model.sheet = .connection }
            Divider()
            Button("Conversation settings…") { model.sheet = .settings }
                .disabled(model.service_host.isEmpty)
            Button("Devices…") { model.sheet = .devices }
            Button("ChatGPT account…") { model.sheet = .chatgpt }
                .disabled(model.service_host.isEmpty)
            Divider()
            Button("View conversation JSON…") {
                #if os(macOS)
                open_window(id: "conversation-json", value: model.conversation.id)
                #else
                model.sheet = .conversation_json
                #endif
            }
            .disabled(model.service_host.isEmpty || model.conversation.id.isEmpty)
        } label: {
            // macOS toolbar menus can take their accessibility name from the symbol ("gearshape")
            // after a redraw, so the icon itself carries the name.
            Label {
                Text("Settings")
            } icon: {
                Image(systemName: "gearshape").accessibilityLabel("Settings")
            }
        }
        .accessibilityLabel("Settings")
        .help("Settings")
        .disabled(!model.initialized)
    }

    /// Shown in place of an empty transcript so a new conversation isn't a blank pane.
    @ViewBuilder private var empty_state: some View {
        if model.creating {
            ProgressView("Creating conversation…")
        } else if !model.initialized || (!model.service_host.isEmpty && !model.loaded) {
            if model.error == nil { ProgressView() }
        } else if model.service_host.isEmpty {
            VStack(spacing: 10) {
                Text("Connect to an Agent service").font(.headline)
                Text("The service holds your ChatGPT sign-in and conversations.")
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
                Button("Connect to service…") { model.sheet = .connection }
            }
            .padding(24)
            .frame(maxWidth: 420)
        } else if model.conversation.id.isEmpty && model.conversation_list.isEmpty && model.notice.isEmpty {
            VStack(spacing: 10) {
                Text("No conversations yet").font(.headline)
                Button("New conversation") { Task { await model.create() } }
            }
        } else if !model.conversation.id.isEmpty, model.conversation.entry_list.isEmpty,
                  model.pending_entry == nil, !model.sending, !model.running {
            VStack(spacing: 6) {
                Text("New conversation").font(.headline)
                Text(device_summary)
                    .foregroundStyle(.secondary)
                    .multilineTextAlignment(.center)
            }
            .padding(24)
            .frame(maxWidth: 420)
            .allowsHitTesting(false)
        }
    }

    private var device_summary: String {
        let names = model.enabled_device_list.map(\.name)
        if model.device_list.isEmpty {
            return "Agent can answer, but no devices are set up to run commands."
        }
        if names.isEmpty {
            return "No devices are enabled, so Agent can answer but can't run commands. Choose a device above to enable it."
        }
        return "Agent can run commands on \(names.formatted(.list(type: .and)))."
    }

    private func computer_unavailable(_ device: Device) -> String? {
        device.id == model.local_device_id ? model.local_computer_unavailable : nil
    }

    private func computer_unavailable_banner(_ reason: String) -> some View {
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange)
            Text(reason).foregroundStyle(.secondary).textSelection(.enabled)
            Spacer(minLength: 0)
            #if os(macOS)
            Button("Desktop Permissions…") { open_window(id: "desktop-permissions") }
            #endif
        }
        .font(.caption)
        .padding(.horizontal)
        .frame(maxWidth: 900)
        .frame(maxWidth: .infinity)
        .padding(.bottom, 8)
    }

    private func message(_ entry: Entry, index: Int? = nil, active: Bool = false) -> some View {
        HStack(alignment: .top) {
            if entry.role == "You" { Spacer(minLength: 40) }
            Group {
                if entry.role == "Desktop permissions" {
                    desktop_permission_action(host: entry.text)
                } else if entry.role == "Search", let index {
                    SearchSourcesView(query: entry.text, service: model.service_host, conversation_id: model.conversation.id,
                                      entry_index: index, running: model.running, image_list: entry.image_result_list ?? [])
                } else if let request = entry.request, request.tool["tool"]?.string == "show_buttons" {
                    AnswerButtonsView(entry: entry, request: request, model: model)
                } else if let request = entry.request {
                    ToolResultView(entry: entry, request: request,
                        device_name: model.device_list.first(where: { $0.id == request.host })?.name ?? request.host,
                        expanded: Binding(
                        get: { expanded_id_set.contains(request.id) },
                        set: { expanded in
                            if expanded { expanded_id_set.insert(request.id) }
                            else { expanded_id_set.remove(request.id) }
                        }
                    ))
                } else {
                    Group {
                        if entry.role == "You" {
                            Text(entry.text).textSelection(.enabled)
                        } else {
                            let urls = entry.role == "Agent" && entry.text.contains("![")
                                ? model.conversation.entry_list.prefix(index ?? 0).flatMap { row in
                                    (row.image_result_list ?? []).flatMap { [$0.image_url, $0.thumbnail_url].compactMap { $0 } }
                                }
                                : []
                            MarkdownContent(source: entry.text, active: active, image_urls: urls).equatable()
                        }
                    }
                        .padding(entry.role == "You" ? 12 : 0)
                        .background {
                            if entry.role == "You" {
                                RoundedRectangle(cornerRadius: 18).fill(.tint.opacity(0.15))
                            }
                        }
                }
            }
            if entry.role != "You" { Spacer(minLength: 0) }
        }
    }

    @ViewBuilder
    private func desktop_permission_action(host: String) -> some View {
        let name = model.device_list.first { $0.id == host }?.name ?? host
        #if os(macOS)
        if host == model.local_device_id {
            Button("Open Desktop Permissions") { open_window(id: "desktop-permissions") }
        } else {
            Text("Open Desktop Permissions in Agent on \(name).")
        }
        #else
        Text("Open Desktop Permissions in Agent on \(name).")
        #endif
    }

    private var composer: some View {
        VStack(alignment: .trailing, spacing: 10) {
            if model.pending != nil && model.pending_entry == nil && !model.sending {
                Button("Open unsent message") { Task { await model.open_pending() } }
            }
            ModelControls(model: model)

            HStack(alignment: .bottom) {
                #if os(macOS)
                ComposerTextInput(text: $model.draft, height: $composer_height, send: model.send)
                    .frame(height: composer_height)
                    .overlay(alignment: .topLeading) {
                        if model.draft.isEmpty {
                            Text("Message Agent…")
                                .foregroundStyle(.tertiary)
                                .padding(.top, 2)
                                .allowsHitTesting(false)
                        }
                    }
                #else
                TextField("Message Agent…", text: $model.draft, axis: .vertical)
                    .textFieldStyle(.plain).lineLimit(2...8)
                    .focused($composer_focused)
                #endif
                Button {
                    if model.running && model.draft.isEmpty {
                        model.perform_conversation_action("stop")
                    } else { model.send() }
                } label: {
                    Image(systemName: model.running && model.draft.isEmpty ? "stop.fill" : "arrow.up")
                        .frame(width: 26, height: 26)
                }
                .buttonStyle(.borderedProminent).buttonBorderShape(.circle)
                .accessibilityLabel(model.running && model.draft.isEmpty ? "Stop" : "Send")
                .disabled(!(model.running && model.draft.isEmpty) && !model.can_send)
            }
            .padding(14)
            .background(.background.secondary, in: RoundedRectangle(cornerRadius: 24))
        }
        // Same width as the conversation column, so wide windows don't stretch the composer.
        .frame(maxWidth: 900)
        .frame(maxWidth: .infinity)
        .padding(16)
    }
}
