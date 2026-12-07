import SwiftUI

@available(macOS 26, *)
struct MacWelcomeButtonStyle: ButtonStyle {
    let prominent: Bool
    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @Environment(\.colorScheme) private var color_scheme

    func makeBody(configuration: Configuration) -> some View {
        let tint = color_scheme == .dark ? Color.white : Color.black
        let glass = prominent ? Glass.regular.tint(tint) : Glass.regular
        let pressed = configuration.isPressed

        configuration.label
            .padding(.vertical, 4)
            .glassEffect(glass.interactive(), in: .capsule)
            .opacity(pressed && reduce_motion ? 0.8 : 1)
            .scaleEffect(pressed && !reduce_motion ? 1.03 : 1)
            .animation(pressed || reduce_motion ? nil : .easeOut(duration: 0.14), value: pressed)
            .contentShape(.capsule)
    }
}
