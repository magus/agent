#if os(macOS)
import SwiftUI

struct AgentCommands: Commands {
    let model: ChatModel
    @Environment(\.openWindow) private var open_window

    var body: some Commands {
        // The chat window shares one model, so a second window would only mirror the first.
        CommandGroup(replacing: .newItem) {
            Button("New Conversation") {
                open_window(id: "chat")
                Task { await model.create() }
            }
                .keyboardShortcut("n")
                .disabled(!model.initialized || model.service_host.isEmpty || model.creating)
        }
        CommandGroup(after: .textEditing) {
            Button("Find…") {
                open_window(id: "chat")
                model.find_request += 1
            }
                .keyboardShortcut("f")
        }
        CommandGroup(replacing: .appSettings) {
            Button("Conversation Settings…") { show(.settings) }
                .keyboardShortcut(",")
                .disabled(model.service_host.isEmpty)
            Button("Devices…") { show(.devices) }
                .disabled(!model.initialized)
            Button("ChatGPT Account…") { show(.chatgpt) }
                .disabled(model.service_host.isEmpty)
            Button("Connect to Service…") { show(.connection) }
                .disabled(!model.initialized)
            Divider()
            Button("Desktop Permissions…") { open_window(id: "desktop-permissions") }
        }
        // Agent ships no help book, so the default "Agent Help" item only showed "Help isn't
        // available". The Help menu keeps the system's menu search.
        CommandGroup(replacing: .help) {}
        CommandGroup(after: .toolbar) {
            Button("Stop Response") { Task { await model.perform(["action": "stop"], for: model.current_target) } }
                .keyboardShortcut(".")
                .disabled(!model.running)
            Button("Conversation JSON") {
                open_window(id: "conversation-json",
                            value: ConversationTarget(service: model.service_host, id: model.conversation.id))
            }
            .keyboardShortcut("j", modifiers: [.command, .option])
            .disabled(model.service_host.isEmpty || model.conversation.id.isEmpty)
        }
    }

    /// Sheets belong to the chat window, so a closed window opens first.
    private func show(_ sheet: ChatSheet) {
        open_window(id: "chat")
        model.sheet = sheet
    }
}
#endif
