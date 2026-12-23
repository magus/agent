import SwiftUI

struct DebugSheet: View {
    enum Action { case replay, back, hide }

    let replaying: Bool
    let has_workspace: Bool
    let select: (Action) -> Void

    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var color_scheme
    @Environment(\.dynamicTypeSize) private var type_size

    var body: some View {
        VStack(spacing: 16) {
            HStack {
                Text("Developer Tools")
                    .font(.title2.bold())
                    .accessibilityAddTraits(.isHeader)
                Spacer()
                Button("Close", systemImage: "xmark") { dismiss() }
                    .labelStyle(.iconOnly)
                    .buttonBorderShape(.circle)
                    .buttonStyle(.bordered)
                    .controlSize(.large)
                    .tint(.primary)
                    .keyboardShortcut(.cancelAction)
            }

            VStack(spacing: 12) {
                Button { select(.replay) } label: {
                    Label("Replay Welcome", systemImage: "play.fill")
                        #if os(macOS)
                        .font(.title2.weight(.semibold))
                        #else
                        .font(.headline)
                        #endif
                        .frame(maxWidth: .infinity, minHeight: 52)
                        .foregroundStyle(color_scheme == .dark ? Color.black : Color.white)
                        .background(color_scheme == .dark ? Color.white : Color.black, in: Capsule())
                }
                .buttonStyle(.plain)

                if replaying {
                    ActionButton(has_workspace ? "Return to Workspace" : "Exit Preview") { select(.back) }
                } else {
                    ActionButton("Hide Debug Button") { select(.hide) }
                }
            }

            Text(verbatim: Bundle.main.build_label)
                .font(.footnote.monospacedDigit())
                .foregroundStyle(.secondary)
                .textSelection(.enabled)
        }
        .padding(24)
        #if os(macOS)
        .frame(width: 336)
        #else
        .presentationDragIndicator(.visible)
        .presentationDetents(type_size.isAccessibilitySize ? [.large] : [.height(250), .large])
        #endif
    }
}
