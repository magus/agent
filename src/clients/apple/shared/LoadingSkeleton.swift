import SwiftUI

struct LoadingSkeleton<Content: View>: View {
    let label: LocalizedStringKey
    @ViewBuilder let content: () -> Content

    @Environment(\.accessibilityReduceMotion) private var reduce_motion

    var body: some View {
        Group {
            if reduce_motion {
                content()
            } else {
                content().phaseAnimator([1.0, 0.72]) { view, opacity in
                    view.opacity(opacity)
                } animation: { _ in
                    // A full pulse takes two seconds.
                    .interaction.speed(0.4)
                }
            }
        }
        .allowsHitTesting(false)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(label)
    }
}
