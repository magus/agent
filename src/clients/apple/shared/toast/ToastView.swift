import SwiftUI

struct ToastView: View {
    let message: ToastPresenter.Message
    let dismiss: () -> Void

    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @GestureState private var drag_offset: CGSize?
    @State private var release_offset: CGSize?

    private var pressed: Bool { drag_offset != nil || release_offset != nil }

    var body: some View {
        Text(verbatim: message.text)
            .font(.body.weight(.medium))
            .foregroundStyle(.white)
            .multilineTextAlignment(.center)
            .lineLimit(1)
            .minimumScaleFactor(0.85)
            .padding(.horizontal, 16)
            #if os(macOS)
            .padding(.vertical, 6)
            #else
            .padding(.vertical, 10)
            #endif
            .background {
                Capsule()
                    .fill(Color(red: 0.141, green: 0.141, blue: 0.149))
                    .overlay {
                        Capsule()
                            .stroke(tint.opacity(0.25), lineWidth: 10)
                            .blur(radius: 4)
                    }
                    .clipShape(Capsule())
                    .overlay { Capsule().strokeBorder(tint.opacity(0.48), lineWidth: 1) }
            }
            .environment(\.colorScheme, .dark)
            .opacity(pressed && reduce_motion ? 0.8 : 1)
            .scaleEffect(pressed && !reduce_motion ? 1.03 : 1)
            .animation(.interaction, value: pressed)
            .contentShape(Capsule())
            .onTapGesture {
                release_offset = drag_offset ?? .zero
                dismiss()
            }
            .simultaneousGesture(swipe)
            .accessibilityRepresentation {
                Button(action: dismiss) { Text(verbatim: message.text) }
            }
            .offset(release_offset ?? drag_offset ?? .zero)
            .animation(drag_offset == nil && !reduce_motion ? .interaction : nil, value: drag_offset == nil)
            .onAppear { AccessibilityNotification.Announcement(message.text).post() }
            .task(id: drag_offset != nil) {
                guard drag_offset == nil else { return }
                try? await Task.sleep(for: .seconds(4))

                guard !Task.isCancelled, drag_offset == nil else { return }
                dismiss()
            }
    }

    static func edge_inset(for width: CGFloat) -> CGFloat {
        #if os(macOS)
        let max_width: CGFloat = 400
        return max(16, (width - max_width) / 2)
        #else
        return 16
        #endif
    }

    private var tint: Color {
        switch message.kind {
        case .error: Color(red: 0.698, green: 0.467, blue: 0.463)
        case .success: Color(red: 0.443, green: 0.608, blue: 0.494)
        }
    }

    private var swipe: some Gesture {
        DragGesture(minimumDistance: 0, coordinateSpace: .global)
            .updating($drag_offset) { value, offset, _ in
                offset = value.translation
            }
            .onEnded { value in
                let travel = value.translation
                let upward = -travel.height
                guard upward > abs(travel.width) else { return }

                let pulled = upward >= 24
                let flicked = upward >= 6 && -value.predictedEndTranslation.height >= 36
                guard pulled || flicked else { return }

                release_offset = travel
                dismiss()
            }
    }
}
