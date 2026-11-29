import SwiftUI
import WebKit
import Synchronization
#if os(macOS)
import ApplicationServices
#endif

// Runs the production views with a local bridge fixture and no paired devices.
@main
struct ChatReviewTests: App {
    @State private var model = ChatModel()
    #if os(macOS)
    @NSApplicationDelegateAdaptor(TestAppDelegate.self) private var delegate
    @Environment(\.openWindow) private var open_window
    @State private var checking_find = false
    #endif

    init() {
        #if os(macOS)
        DesktopRestartDelayTests.check()
        #endif
    }

    var body: some Scene {
        #if os(macOS)
        Window("Chat", id: "chat") { content }
            .commands { AgentCommands(model: model) }
        Window("Desktop Permissions", id: "desktop-permissions") { DesktopPermissionsView() }
        WindowGroup("Conversation JSON", id: "conversation-json", for: String.self) { $id in
            if let id {
                ConversationJSONView(id: id)
                    .modifier(CloseOnServiceChange(model: model))
            }
        }
        #else
        WindowGroup { content }
        #endif
    }

    @ViewBuilder private var content: some View {
        #if os(macOS)
        if CommandLine.arguments.contains("--answer-buttons") {
            ChatView(model: model)
                .task { await check_visible_text(message: "Selection received", button: "Afternoon") }
        } else if CommandLine.arguments.contains("--rename-peer") {
            DevicesView().task { await RenameDeviceTests.check() }
        } else if CommandLine.arguments.contains("--copy-receipt") {
            ChatView(model: model)
                .task { await check_visible_text(message: "SHA-256 verified", button: "Copy example.txt, phone, completed") }
        } else if CommandLine.arguments.contains("--permission-button") {
            ChatView(model: model)
                .task { await check_permission_button() }
        } else if CommandLine.arguments.contains("--long-history") {
            ChatView(model: model)
                .task { await check_long_history() }
        } else if CommandLine.arguments.contains("--switch-service") {
            ChatView(model: model)
                .task { await check_service_windows() }
        } else if CommandLine.arguments.contains("--find") {
            ChatView(model: model)
                .onAppear {
                    guard !checking_find else { return }
                    checking_find = true
                    // Closing the window must not cancel the test.
                    Task { await FindAfterClose.check() }
                }
        } else { fixture_view }
        #else
        fixture_view
        #endif
    }

    @ViewBuilder private var fixture_view: some View {
        if CommandLine.arguments.contains("--startup-error") {
            ChatView(model: model)
                #if os(macOS)
                .task { await check_startup_failure() }
                #endif
        } else if CommandLine.arguments.contains("--conversation-error") {
            ChatView(model: model)
                #if os(macOS)
                .task { await check_conversation_error() }
                #endif
        } else if CommandLine.arguments.contains("--chat-error") {
            ChatView(model: model)
                #if os(macOS)
                .task { await check_visible_text(message: chat_error_message, check_banner: true) }
                #endif
        } else if CommandLine.arguments.contains("--connection-error") {
            ServiceConnectionView(model: model)
                #if os(macOS)
                .task { await check_visible_text(message: "Service fixture is offline", button: "Offline service") }
                #endif
                .onAppear { model.service_list = [Device(id: "offline", name: "Offline service")] }
        } else {
            ConversationJSONView(id: "long-line")
                .task { await check_renderer() }
        }
    }

    #if os(macOS)
    @MainActor
    private func check_startup_failure() async {
        let application = AXUIElementCreateApplication(getpid())
        AXUIElementSetAttributeValue(application, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
        let deadline = ContinuousClock.now + .seconds(10)
        while ContinuousClock.now < deadline {
            var labels = Set<String>()
            var elements = attribute(application, kAXWindowsAttribute) as? [AXUIElement] ?? []
            while let element = elements.popLast() {
                for key in [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute] {
                    if let text = attribute(element, key) as? String { labels.insert(text) }
                }
                elements += attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
            }
            if labels.contains("Startup fixture failed") {
                print("Startup diagnostic appeared on screen")
                exit(1)
            }
            if labels.contains("Agent couldn’t start") && labels.contains("Try Again") {
                print("Startup failure showed retry and hid diagnostic")
                exit(0)
            }
            try? await Task.sleep(for: .milliseconds(50))
        }
        print("Missing startup message or retry button")
        exit(1)
    }

    @MainActor
    private func check_permission_button() async {
        let application = AXUIElementCreateApplication(getpid())
        AXUIElementSetAttributeValue(application, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
        let deadline = ContinuousClock.now + .seconds(10)
        var label_set = Set<String>()
        while ContinuousClock.now < deadline {
            if NSApp.windows.contains(where: { $0.title == "Desktop Permissions" && $0.isVisible }) {
                print("Chat button opened Desktop Permissions")
                exit(0)
            }
            var element_list = attribute(application, kAXWindowsAttribute) as? [AXUIElement] ?? []
            while let element = element_list.popLast() {
                let title = attribute(element, kAXTitleAttribute) as? String
                let label = attribute(element, kAXDescriptionAttribute) as? String
                label_set.formUnion([title, label].compactMap { $0 })
                if [title, label].contains("Open Desktop Permissions") {
                    AXUIElementPerformAction(element, kAXPressAction as CFString)
                    break
                }
                let children = attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
                element_list.append(contentsOf: children)
            }
            try? await Task.sleep(for: .milliseconds(50))
        }
        print("Missing Desktop Permissions window. Controls: \(label_set). Chat: \(model.conversation.id), host: \(model.local_device_id)")
        exit(1)
    }

    @MainActor
    private func check_long_history() async {
        let deadline = ContinuousClock.now + .seconds(30)
        var peak_renderers = 0
        while ContinuousClock.now < deadline {
            var view_list = NSApp.windows.compactMap(\.contentView)
            var renderer_count = 0
            var latest_visible = false
            while let view = view_list.popLast() {
                if let web_view = view as? WKWebView {
                    renderer_count += 1
                    if web_view.visibleRect.height > 0 {
                        let script = "document.body?.innerText.includes('Latest fixture reply')"
                        if (try? await web_view.evaluateJavaScript(script)) as? Bool == true {
                            latest_visible = true
                        }
                    }
                } else {
                    view_list.append(contentsOf: view.subviews)
                }
            }
            peak_renderers = max(peak_renderers, renderer_count)
            if latest_visible {
                precondition(peak_renderers < 16, "Offscreen replies created renderers at startup")
                print("Long history opened with peak sampled renderer count \(peak_renderers)")
                exit(0)
            }
            try? await Task.sleep(for: .milliseconds(30))
        }
        print("Latest reply missing, peak sampled renderers \(peak_renderers)")
        exit(1)
    }

    @MainActor
    private func check_service_windows() async {
        await model.run()
        precondition(model.service_host == "first service")
        open_window(id: "conversation-json", value: "first chat")
        open_window(id: "conversation-json", value: "second chat")
        let deadline = ContinuousClock.now + .seconds(5)
        while NSApp.windows.filter({ $0.title == "Conversation JSON" && $0.isVisible }).count != 2 {
            guard ContinuousClock.now < deadline else { exit(1) }
            try? await Task.sleep(for: .milliseconds(30))
        }
        model.sheet = .settings
        await Task.yield()
        do { try await model.connect(to: "second service") }
        catch { preconditionFailure(error.localizedDescription) }
        precondition(model.conversation.id == "second service chat")
        while NSApp.windows.contains(where: { $0.title == "Conversation JSON" && $0.isVisible }) {
            guard ContinuousClock.now < deadline else { exit(1) }
            try? await Task.sleep(for: .milliseconds(30))
        }
        precondition(model.sheet == nil && NSApp.windows.contains(where: { $0.isVisible }))
        print("Closed both JSON windows after switching services")
        exit(0)
    }

    @MainActor
    private func check_conversation_error() async {
        await model.run()
        model.service_host = "fixture"
        model.conversation = Conversation(id: "first")
        model.perform_conversation_action("stop")
        model.conversation = Conversation(id: "second")
        try? await Task.sleep(for: .milliseconds(250))
        precondition(model.conversation_error == nil)
        model.conversation = Conversation(id: "first")
        precondition(model.conversation_error == "Couldn’t stop the response.")
        precondition(model.error != model.conversation_error)

        model.sheet = .conversation_json
        model.perform_conversation_action("stop")
        try? await Task.sleep(for: .milliseconds(15))
        model.service_host = "other"
        model.service_host = "fixture"
        try? await Task.sleep(for: .milliseconds(250))
        precondition(model.sheet == nil && model.conversation_error == nil)
        await model.perform(["action": "stop", "service": "fixture", "id": "first"])
        await check_visible_text(message: "Couldn’t stop the response.")
    }

    @MainActor
    private func check_visible_text(
        message: String,
        button: String? = nil,
        check_banner: Bool = false
    ) async {
        var waiting_for_button = button
        let application = AXUIElementCreateApplication(getpid())
        AXUIElementSetAttributeValue(application, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)
        let deadline = ContinuousClock.now + .seconds(10)
        while ContinuousClock.now < deadline {
            var stack = attribute(application, kAXWindowsAttribute) as? [AXUIElement] ?? []
            while let element = stack.popLast() {
                let title = attribute(element, kAXTitleAttribute) as? String
                let label = attribute(element, kAXDescriptionAttribute) as? String
                let value = attribute(element, kAXValueAttribute) as? String
                if let button = waiting_for_button, title == button || label == button {
                    if AXUIElementPerformAction(element, kAXPressAction as CFString) == .success {
                        waiting_for_button = nil
                    }
                }
                if [title, label, value].contains(message) {
                    if check_banner {
                        guard let window = NSApp.windows.first(where: { $0.isVisible && $0.contentView != nil }),
                              let position = attribute(element, kAXPositionAttribute),
                              let size = attribute(element, kAXSizeAttribute),
                              let screen = NSScreen.screens.first else { exit(1) }
                        var origin = CGPoint.zero
                        var extent = CGSize.zero
                        AXValueGetValue(position as! AXValue, .cgPoint, &origin)
                        AXValueGetValue(size as! AXValue, .cgSize, &extent)
                        let window_top = screen.frame.maxY - window.frame.maxY
                        guard origin.y >= window_top, origin.y < window_top + window.frame.height / 2,
                              extent.height > 24 else {
                            print("Expected wrapped error near top of chat; got \(origin), \(extent)")
                            exit(1)
                        }
                    }
                    print("Visible text passed: \(message)")
                    exit(0)
                }
                let children = attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
                stack.append(contentsOf: children)
            }
            try? await Task.sleep(for: .milliseconds(50))
        }
        print("Missing visible text: \(message)")
        exit(1)
    }

    private func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
        var value: CFTypeRef?
        AXUIElementCopyAttributeValue(element, name as CFString, &value)
        return value
    }
    #endif

    @MainActor
    private func check_renderer() async {
        do {
            let deadline = ContinuousClock.now + .seconds(20)
            while ContinuousClock.now < deadline {
                if let web_view = find_web_view(),
                   let ready = try await web_view.evaluateJavaScript("document.querySelector('code')?.textContent.includes('END_MARKER') ?? false") as? Bool,
                   ready {
                    let file = Bundle.main.url(forResource: "checkLayout", withExtension: "js")!
                    let script = try String(contentsOf: file, encoding: .utf8)
                    let result = try await web_view.callAsyncJavaScript(script, arguments: [:], in: nil, contentWorld: .page)
                    print("Layout passed: \(result ?? "")")
                    exit(0)
                }
                try await Task.sleep(for: .milliseconds(50))
            }
            throw ClientError(message: "Timed out waiting for the JSON viewer")
        } catch {
            print("Layout failed: \(error)")
            exit(1)
        }
    }

    @MainActor
    private func find_web_view() -> WKWebView? {
        #if os(macOS)
        var views = NSApp.windows.compactMap(\.contentView)
        #else
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        var views: [UIView] = scenes.flatMap(\.windows)
        #endif
        while let view = views.popLast() {
            if let web_view = view as? WKWebView { return web_view }
            views.append(contentsOf: view.subviews)
        }
        return nil
    }
}

private let fixture_answer = Mutex<String?>(nil)
private let fixture_peer_name = Mutex<String?>(nil)
private let received_chat_snapshot = Mutex(false)
private let fixture_host = Mutex("first service")
private let chat_error_message = "Couldn’t load conversations.\nThe connection closed before the service finished sending the conversation list. Try connecting again."

// Only the bridge responses used by these three views are needed.
@_cdecl("agent_request")
func fixture_request(_ input: UnsafePointer<CChar>) -> UnsafeMutablePointer<CChar>? {
    let data = Data(String(cString: input).utf8)
    let request = try! JSONSerialization.jsonObject(with: data) as! [String: Any]
    let response: [String: Any]
    switch request["action"] as? String {
    case "answer":
        precondition(request["service"] as? String == "first service")
        precondition(request["id"] as? String == "first service chat")
        precondition(request["request_id"] as? String == "q1")
        precondition(request["label"] as? String == "Afternoon")
        fixture_answer.withLock { $0 = "Afternoon" }
        response = ["ok": true, "result": [:]]
    case "device_view":
        let name = fixture_peer_name.withLock { $0 }
        let peer: [String: Any] = [
            "id": "office", "name": name ?? "Office Mac", "reported_name": "Office Mac",
            "name_override": name as Any, "address": "127.0.0.1", "outgoing": true,
            "incoming": false, "pending": false, "blocked": false, "discovered": true,
            "status": "Connected"
        ]
        response = ["ok": true, "result": ["name": "This Mac", "can_invite": true, "device_list": [peer]]]
    case "device_action":
        let action = request["request"] as! [String: Any]
        precondition(action["operation"] as? String == "rename_peer" && action["id"] as? String == "office")
        fixture_peer_name.withLock { $0 = action["name"] as? String }
        response = ["ok": true, "result": [:]]
    case "conversation_json":
        precondition(request["service"] == nil)
        let line = String(repeating: "long JSON string ", count: 60) + "END_MARKER"
        response = ["ok": true, "result": "\"\(line)\""]
    case "initialize":
        if !CommandLine.arguments.contains("--startup-error") {
            response = ["ok": true, "result": [:]]
        } else {
            response = ["ok": false, "error": "Startup fixture failed"]
        }
    case "stop":
        precondition(request["id"] as? String == "first")
        Thread.sleep(forTimeInterval: 0.08)
        response = ["ok": false, "error": "Couldn’t stop the response."]
    case "snapshot":
        if CommandLine.arguments.contains("--chat-error") {
            let already_loaded = received_chat_snapshot.withLock { loaded in
                let previous = loaded
                loaded = true
                return previous
            }
            if already_loaded {
                response = ["ok": false, "error": chat_error_message]
                break
            }
        }
        let testing_stop = CommandLine.arguments.contains("--conversation-error")
        let host = testing_stop ? "fixture" : fixture_host.withLock { $0 }
        let id = testing_stop ? "first" : host + " chat"
        var entry_list: [[String: Any]] = []
        if CommandLine.arguments.contains("--long-history") {
            for index in 0..<32 {
                entry_list.append(["role": "You", "text": "Question \(index)"])
                let reply = String(repeating: "Example paragraph.\n\n", count: 8)
                entry_list.append(["role": "Agent", "text": reply])
            }
            entry_list.append(["role": "Agent", "text": "Latest fixture reply"])
        }
        if CommandLine.arguments.contains("--permission-button") {
            entry_list = [["role": "Desktop permissions", "text": "fixture-mac"]]
        }
        if CommandLine.arguments.contains("--copy-receipt") {
            let tool: [String: Any] = [
                "tool": "copy", "source": ["device": "Mac", "path": "/example.txt"],
                "destination": ["device": "phone", "path": "/copied.txt"]
            ]
            let request: [String: Any] = [
                "id": "copy1", "host": "phone", "status": "completed", "finished": true, "tool": tool
            ]
            entry_list = [["role": "Tool", "text": "SHA-256 verified", "request": request]]
        }
        if CommandLine.arguments.contains("--answer-buttons") {
            let answer = fixture_answer.withLock { $0 }
            let tool: [String: Any] = [
                "tool": "show_buttons", "question": "When should we meet?", "buttons": ["Morning", "Afternoon"]
            ]
            let request: [String: Any] = [
                "id": "q1", "host": "", "status": answer == nil ? "waiting" : "answered",
                "finished": answer != nil, "tool": tool
            ]
            entry_list = [["role": "Tool", "text": answer ?? "", "request": request]]
            if answer != nil { entry_list.append(["role": "You", "text": "Selection received"]) }
        }
        let snapshot: [String: Any] = [
            "service_host": host, "conversation": ["id": id, "model": "", "entry_list": entry_list],
            "conversation_list": [["id": id, "title": id]], "notice": "", "revision": 1,
            "service_list": [], "pending_departures": [], "running": false, "available_target_list": [], "target_list": [],
            "default_target_list": [], "model_settings": ["model": ""],
            "local_device_id": "fixture-mac", "local_unavailable_tools": [:],
        ]
        response = ["ok": true, "result": snapshot]
    case "models":
        response = ["ok": true, "result": []]
    case "connect" where CommandLine.arguments.contains("--switch-service"):
        fixture_host.withLock { $0 = request["host"] as! String }
        response = ["ok": true, "result": [:]]
    case "connect":
        response = ["ok": false, "error": "Service fixture is offline"]
    default:
        preconditionFailure("Unexpected fixture request")
    }
    let json = try! JSONSerialization.data(withJSONObject: response)
    return strdup(String(decoding: json, as: UTF8.self))
}

@_cdecl("agent_string_free")
func fixture_free(_ value: UnsafeMutablePointer<CChar>?) {
    free(value)
}
