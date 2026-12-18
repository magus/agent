import SwiftUI

@available(macOS 26, *)
struct MacGlassButtonStyle: ButtonStyle {
    enum Kind { case prominent, regular, icon }
    let kind: Kind
    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @Environment(\.colorScheme) private var color_scheme

    func makeBody(configuration: Configuration) -> some View {
        let neutral = color_scheme == .dark ? Color.white : Color.black
        let tint = configuration.role == .destructive ? ActionButton.destructive_tint : neutral
        let glass = kind == .prominent ? Glass.regular.tint(tint) : Glass.regular
        let pressed = configuration.isPressed

        configuration.label
            .padding(.vertical, kind == .icon ? 0 : 4)
            .glassEffect(glass.interactive(), in: .capsule)
            .overlay {
                if kind == .icon {
                    Capsule()
                        .fill(tint.opacity(pressed ? 0.16 : 0))
                        .allowsHitTesting(false)
                }
            }
            .opacity(pressed && reduce_motion ? 0.8 : 1)
            .scaleEffect(pressed && !reduce_motion ? 1.03 : 1)
            .animation(.interaction, value: pressed)
            .contentShape(.capsule)
    }
}
