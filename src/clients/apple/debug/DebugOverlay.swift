import SwiftUI

#if !AGENT_DEBUG
#error("Exclude the debug directory from standard Agent builds.")
#endif

struct DebugOverlay: ViewModifier {
    let launching: Bool
    let has_workspace: Bool

    @State private var hidden = false
    @State private var showing_tools = false
    @State private var pending_action: DebugSheet.Action?
    @State private var replay_id: UUID?
    @State private var greeting = false

    func body(content: Content) -> some View {
        content
            .allowsHitTesting(replay_id == nil)
            .accessibilityHidden(replay_id != nil)
            .opacity(replay_id == nil ? 1 : 0)
            .overlay {
                if let replay_id {
                    WelcomePreview(
                        show_tools: { showing_tools = true },
                        finished: { greeting = false }
                    )
                    .id(replay_id)
                }
            }
            .overlay {
                if !hidden && !launching && !greeting {
                    DebugButton { showing_tools = true }
                }
            }
            .sheet(isPresented: $showing_tools, onDismiss: perform_action) {
                DebugSheet(replaying: replay_id != nil, has_workspace: has_workspace) { action in
                    pending_action = action
                    showing_tools = false
                }
            }
    }

    // Wait for the sheet to leave before starting the first frame.
    private func perform_action() {
        defer { pending_action = nil }

        switch pending_action {
        case .replay:
            greeting = true
            replay_id = UUID()
        case .back:
            replay_id = nil
        case .hide:
            hidden = true
        case nil:
            break
        }
    }
}
