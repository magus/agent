import Foundation
import Observation
#if os(iOS)
import UIKit
#endif

enum ChatSheet: String, Identifiable {
    case connection, settings, devices, chatgpt, conversation_json
    var id: String { rawValue }
}

@MainActor @Observable
final class ChatModel {
    var workspace_link_id: String?
    var sheet: ChatSheet?

    func open_workspace_link(_ url: URL) {
        guard let id = WorkspaceLink.id(in: url.absoluteString) else { return }
        workspace_link_id = id
        if initialized { sheet = service_host.isEmpty ? nil : .connection }
    }

    /// Bumped by the Mac Find command; each change moves focus to the title search. A count, not a
    /// flag, so a request made while the window is closed can't leave it stuck.
    var find_request = 0
    private(set) var creating = false
    var conversation = Conversation()
    var conversation_list: [ConversationRecord] = []
    var pending_departures: [String] = []
    var service_list: [Device] = []
    var enabled_device_list: [Device] = []
    var device_list: [Device] = []
    var model_option_list: [ModelOption] = []
    var default_device_id_list: [String] = []
    var default_model_settings = ModelSettings()
    /// True once the client has a first answer (or error) from the service.
    private(set) var loaded = false
    var showing_device_chips = false
    var local_device_id = ""
    /// Why computer use is off on this device, with the fix; nil when it is available.
    var local_computer_unavailable: String?
    var saving_devices = false
    private(set) var connection_revision = 0
    var service_host = "" {
        didSet {
            guard service_host != oldValue else { return }
            if service_host.isEmpty && oldValue.contains("/") { drafts.remove_workspace(oldValue) }
            connection_revision += 1
            sheet = !service_host.isEmpty && workspace_link_id != nil ? .connection : nil
            error = nil
            refresh_error = nil
            error_by_conversation.removeAll()
            selection_error_by_conversation.removeAll()
            selecting_conversation_id = nil
            model_option_list = []
            models_host = ""
            next_model_check = .distantPast
            model_save_count = 0
            sending = false
            saving_devices = false
            creating = false
            draft_key = ""
            draft = ""
        }
    }
    var draft = "" {
        didSet { drafts.write(draft, key: draft_key) }
    }
    var selected_model = ""
    var selected_effort = ""
    var running = false
    var sending = false
    var error: String?
    private var selection_error_by_conversation: [String: String] = [:]
    private var error_by_conversation: [String: String] = [:]

    var conversation_error: String? {
        selection_error_by_conversation[conversation.id] ?? error_by_conversation[conversation.id]
    }

    /// The error the last failed refresh showed; a later successful refresh clears it if still shown.
    private var refresh_error: String?
    private(set) var initialized = false
    var notice = ""
    private(set) var pending: PendingMessage?

    var pending_entry: Entry? {
        guard let pending, pending.service == service_host,
              pending.conversation_id == conversation.id else { return nil }
        return pending.entry
    }

    var pending_failure: String? { pending_entry == nil ? nil : pending?.failure }

    var can_send: Bool {
        selecting_conversation_id == nil && !sending && !running && !conversation.has_pending_tools
            && pending == nil && !selected_model.isEmpty
            && !conversation.id.isEmpty && !draft.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    private let client = Client()
    private var initialization_task: Task<Void, Never>?
    private var poll_task: Task<Void, Never>?
    private var next_model_check = Date.distantPast
    private var models_host = ""
    private var model_save_count = 0
    private let drafts = ChatDrafts()
    private var draft_key = ""
    private var selecting_conversation_id: String?

    func run() async {
        if initialization_task == nil {
            initialization_task = Task { await initialize() }
        }
        await initialization_task?.value
    }

    private func initialize() async {
        error = nil

        do {
            let directory = try FileManager.default.url(
                for: .applicationSupportDirectory, in: .userDomainMask,
                appropriateFor: nil, create: true
            ).appendingPathComponent("Agent", isDirectory: true)
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            #if os(iOS)
            let device_name = UIDevice.current.name
            #else
            let device_name = Host.current().localizedName ?? "Mac"
            #endif
            try await client.perform(["action": "initialize", "directory": directory.path, "name": device_name])
            await refresh()
            guard initialized else {
                initialization_task = nil
                return
            }
            let has_pending_request = UserDefaults.standard.data(forKey: "pending_workspace_request") != nil
            if !service_host.isEmpty && sheet == nil && (workspace_link_id != nil || has_pending_request) {
                sheet = .connection
            }
            poll_task = Task { await poll() }
        } catch {
            initialization_task = nil
            NSLog("Agent startup failed: %@", error.localizedDescription)
            self.error = error.localizedDescription
        }
    }

    private func poll() async {
        defer { poll_task = nil }

        while !Task.isCancelled {
            // Fast while a reply or delivery is in flight; otherwise only changes from other
            // devices arrive this way (actions refresh at once), so idle polling can be slower.
            let busy = running || sending || pending != nil || creating
            do { try await Task.sleep(for: .milliseconds(busy ? 250 : 1000)) }
            catch { return }
            await refresh()
        }
    }

    func refresh() async {
        var revision = connection_revision
        do {
            let snapshot = try await client.request([
                "action": "snapshot",
                "showing_device_chips": showing_device_chips,
            ], as: Snapshot.self)
            guard revision == connection_revision else { return }
            let changed_conversation = conversation.id != snapshot.conversation.id || service_host != snapshot.service_host
            service_host = snapshot.service_host
            initialized = true
            revision = connection_revision
            if let selecting_conversation_id, snapshot.conversation.id != selecting_conversation_id {
                return
            }
            if conversation != snapshot.conversation { conversation = snapshot.conversation }
            notice = snapshot.notice
            if conversation_list != snapshot.conversation_list {
                conversation_list = snapshot.conversation_list
            }
            pending_departures = snapshot.pending_departures
            service_list = snapshot.service_list
            running = snapshot.running
            enabled_device_list = snapshot.target_list
            device_list = snapshot.available_target_list
            default_device_id_list = snapshot.default_target_list
            default_model_settings = snapshot.model_settings
            loaded = snapshot.revision > 0
            local_device_id = snapshot.local_device_id
            local_computer_unavailable = snapshot.local_unavailable_tools["computer"]

            let next_draft_key = service_host + "/" + conversation.id
            if !conversation.id.isEmpty && draft_key != next_draft_key {
                let preserve_initial_draft = draft_key.isEmpty && !draft.isEmpty
                draft_key = next_draft_key
                if preserve_initial_draft { drafts.write(draft, key: draft_key) }
                else { draft = drafts.read(draft_key) }
            }

            if !sending && pending != snapshot.pending { pending = snapshot.pending }
            if model_save_count == 0 || changed_conversation {
                selected_model = conversation.model
                selected_effort = conversation.reasoning_effort ?? ""
            }
            let waiting_for_models = model_option_list.isEmpty && Date.now >= next_model_check
            if !service_host.isEmpty && (models_host != service_host || waiting_for_models) {
                let options = try await client.request(["action": "models"], as: [ModelOption].self)
                guard revision == connection_revision else { return }
                model_option_list = options
                models_host = service_host
                next_model_check = Date.now.addingTimeInterval(15)
            }
            // Fall back to the first model only once a loaded conversation has none, so the picker
            // never flashes a model the conversation doesn't use.
            if selected_model.isEmpty && !conversation.id.isEmpty && conversation.model.isEmpty {
                selected_model = model_option_list.first?.model ?? ""
            }
            if refresh_error != nil {
                if error == refresh_error { error = nil }
                refresh_error = nil
            }
        } catch {
            guard revision == connection_revision else { return }
            self.error = error.localizedDescription
            refresh_error = self.error
        }
    }

    func perform_conversation_action(_ action: String) {
        let id = conversation.id
        guard !id.isEmpty else { return }
        let revision = connection_revision
        let host = service_host
        Task {
            guard revision == connection_revision else { return }
            await perform(["action": action, "service": host, "id": id])
        }
    }

    func perform(_ request: [String: Any]) async {
        let revision = connection_revision
        let target = request["id"] as? String
        do {
            try await client.perform(request)
            guard revision == connection_revision else { return }
            if let target { error_by_conversation[target] = nil }
            await refresh()
        } catch {
            guard revision == connection_revision else { return }
            if let target {
                error_by_conversation[target] = error.localizedDescription
            } else {
                self.error = error.localizedDescription
            }
        }
    }

    func create() async {
        guard !creating else { return }
        let revision = connection_revision
        creating = true
        defer { if revision == connection_revision { creating = false } }
        await perform(["action": "create"])
    }

    func select(_ id: String) async {
        guard id != conversation.id else { return }

        let revision = connection_revision
        selecting_conversation_id = id
        draft_key = service_host + "/" + id
        draft = drafts.read(draft_key)
        conversation = Conversation(id: id)
        selected_model = ""
        selected_effort = ""
        enabled_device_list = []
        running = false

        do {
            try await client.perform(["action": "select", "id": id])
            guard revision == connection_revision, selecting_conversation_id == id else { return }
            selection_error_by_conversation[id] = nil
        } catch {
            guard revision == connection_revision, selecting_conversation_id == id else { return }
            selection_error_by_conversation[id] = error.localizedDescription
        }
        selecting_conversation_id = nil
        await refresh()
    }

    func connect(to host: String) async throws {
        try await client.perform(["action": "connect", "host": host])
        error = nil
        await refresh()
    }

    func pair(_ invitation: String) async throws {
        let invitation = invitation.trimmingCharacters(in: .whitespacesAndNewlines)
        try await client.perform(["action": "pair", "invitation": invitation])
        await refresh()
    }

    func send() {
        let prompt = draft.trimmingCharacters(in: .whitespacesAndNewlines)
        guard can_send else { return }

        let settings = ModelSettings(model: selected_model,
                                     reasoning_effort: selected_effort.isEmpty ? nil : selected_effort)
        do {
            pending = try client.prepare_delivery(
                service: service_host, conversation_id: conversation.id,
                prompt: prompt, settings: settings
            )
            draft = ""
            retry_pending()
        } catch {
            error_by_conversation[conversation.id] = error.localizedDescription
        }
    }

    func retry_pending() {
        guard pending != nil, !sending else { return }
        deliver(["action": "retry"])
    }

    private func deliver(_ request: [String: Any]) {
        guard let message = pending else { return }
        let revision = connection_revision
        let id = message.conversation_id
        guard service_host == message.service else { return }
        sending = true
        error_by_conversation[id] = nil
        pending?.failure = nil

        Task {
            var delivery_error: String?
            do {
                try await client.perform(request)
            } catch {
                delivery_error = error.localizedDescription
            }
            guard revision == connection_revision else { return }
            sending = false
            await refresh()
            guard revision == connection_revision else { return }
            let saved_failure = pending?.service == message.service
                && pending?.conversation_id == id && pending?.failure != nil
            if !saved_failure { error_by_conversation[id] = delivery_error }
        }
    }

    func open_pending() async {
        guard let pending else { return }
        if service_host != pending.service {
            await perform(["action": "connect", "host": pending.service])
            guard service_host == pending.service else { return }
        }
        await select(pending.conversation_id)
    }

    func save_model() async {
        guard !conversation.id.isEmpty else { return }
        await perform([
            "action": "set_model", "service": service_host,
            "id": conversation.id, "settings": settings,
        ])
    }

    func choose_model(_ value: String) {
        selected_model = value
        let effort_list = model_option_list.first { $0.model == value }?.reasoning_effort_list ?? []
        if !effort_list.contains(selected_effort) { selected_effort = "" }
        save_selected_model()
    }

    func choose_effort(_ value: String) {
        selected_effort = value
        save_selected_model()
    }

    func toggle_device(_ device: Device) async {
        guard !saving_devices, !conversation.id.isEmpty else { return }
        let revision = connection_revision
        saving_devices = true
        defer { if revision == connection_revision { saving_devices = false } }

        var target_list = enabled_device_list.map(\.id)
        if target_list.contains(device.id) { target_list.removeAll { $0 == device.id } }
        else { target_list.append(device.id) }

        await perform([
            "action": "set_targets", "service": service_host,
            "id": conversation.id, "target_list": target_list,
        ])
    }

    func save_defaults(_ settings: ModelSettings, device_id_list: [String]) async throws {
        try await client.perform(["action": "set_model_defaults", "settings": settings.request_value])
        try await client.perform(["action": "set_device_defaults", "target_list": device_id_list])
        await refresh()
    }

    private func save_selected_model() {
        guard !conversation.id.isEmpty else { return }
        let request: [String: Any] = [
            "action": "set_model", "service": service_host,
            "id": conversation.id, "settings": settings,
        ]
        let revision = connection_revision
        model_save_count += 1
        Task {
            guard revision == connection_revision else { return }
            await perform(request)
            guard revision == connection_revision else { return }
            model_save_count -= 1
            if model_save_count == 0 { await refresh() }
        }
    }

    private var settings: [String: Any] {
        var value: [String: Any] = ["model": selected_model]
        if !selected_effort.isEmpty { value["reasoning_effort"] = selected_effort }
        return value
    }
}
