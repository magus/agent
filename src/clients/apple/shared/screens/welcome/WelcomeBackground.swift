import SwiftUI

struct WelcomeBackground: View {
    @Environment(\.colorScheme) private var color_scheme
    let ripple_list: [WelcomeRipple]
    let reveal_workspace: Bool

    var body: some View {
        ZStack {
            if !reveal_workspace { AppBackground() }

            Canvas { context, size in
                if reveal_workspace && ripple_list.isEmpty { return }

                let dark = color_scheme == .dark
                let field = Path(CGRect(origin: .zero, size: size))
                if reveal_workspace && !dark {
                    context.fill(field, with: .color(.white))
                }

                let center = CGPoint(x: size.width / 2, y: size.height * 0.39)
                let radius = min(size.width * 1.06, size.height * 0.49)
                let wash = dark ? charcoal_light : Gradient(colors: [
                    Color(red: 0.52, green: 0.58, blue: 0.65).opacity(0.15),
                    Color.black.opacity(0.025),
                ])

                context.fill(
                    field,
                    with: .radialGradient(wash, center: center, startRadius: 0, endRadius: radius)
                )

                let pitch: CGFloat = 27
                let diameter: CGFloat = 3.5
                let first_x = center.x.truncatingRemainder(dividingBy: pitch) - pitch / 2 - diameter / 2

                var dots = Path()
                var lit = [Path](repeating: Path(), count: 24)
                for y in stride(from: -diameter, to: size.height, by: pitch) {
                    for x in stride(from: first_x, to: size.width + diameter, by: pitch) {
                        let dot = CGRect(x: x, y: y, width: diameter, height: diameter)
                        if ripple_list.isEmpty {
                            dots.addEllipse(in: dot)
                        } else {
                            displace(dot, dots: &dots, lit: &lit)
                        }
                    }
                }

                let ink = dark ? Color.white : Color.black
                context.fill(dots, with: .color(ink.opacity(dark ? 0.031 : 0.04)))
                let tint = dark ? Color(red: 1, green: 0.89, blue: 0.74) : Color(red: 0.22, green: 0.3, blue: 0.42)
                for (i, path) in lit.enumerated() where !path.isEmpty {
                    let alpha = Double(i + 1) / Double(lit.count)
                    context.fill(path, with: .color(tint.opacity(0.035 + 0.29 * alpha)))
                }

                // Cut through the dots and their backing together. Leave the crest intact.
                if reveal_workspace, let wave = ripple_list.first {
                    context.blendMode = .destinationOut
                    let edge = Gradient(colors: [.white, .white.opacity(0.8), .white.opacity(0.2), .clear])
                    let opening = GraphicsContext.Shading.radialGradient(
                        edge,
                        center: wave.center,
                        startRadius: CGFloat(max(0, wave.radius - WelcomeRipple.wake_width)),
                        endRadius: CGFloat(wave.radius)
                    )
                    context.fill(field, with: opening)
                }
            }
            .allowsHitTesting(false)
        }
        .ignoresSafeArea()
        #if os(iOS)
        .allowsHitTesting(false)
        #endif
        .accessibilityHidden(true)
    }

    // Group dots by brightness so even a large window takes only a few draw calls.
    private func displace(_ dot: CGRect, dots: inout Path, lit: inout [Path]) {
        var position = dot
        var light: Float = 0
        for ripple in ripple_list {
            let dx = Float(dot.midX - ripple.center.x)
            let dy = Float(dot.midY - ripple.center.y)
            let distance = sqrt(dx * dx + dy * dy)
            let delta = distance - ripple.radius
            if abs(delta) > 150 { continue }

            let crest = WelcomeTiming.bell(delta, width: 41)
            let wake = WelcomeTiming.bell(delta + 45, width: 37)
            let offset = ripple.strength * (13 * crest - 4 * wake) / (distance + 1)
            position.origin.x += CGFloat(dx * offset)
            position.origin.y += CGFloat(dy * offset)
            light += ripple.strength * (crest + 0.15 * wake)
        }

        let index = Int((Float(lit.count) * min(1, light)).rounded())
        if index > 0 {
            let radius = CGFloat(min(1, light)) * 0.52
            lit[index - 1].addEllipse(in: position.insetBy(dx: -radius, dy: -radius))
        } else {
            dots.addEllipse(in: position)
        }
    }

    private var charcoal_light: Gradient {
        // Samples across the pool of light, from the icon center to the unlit field.
        let stops: [(CGFloat, Double, Double, Double)] = [
            (0, 26, 27, 30), (0.17, 24, 26, 28), (0.33, 21, 22, 23),
            (0.5, 17, 18, 19), (0.67, 15, 15, 15), (0.83, 14, 14, 14), (1, 13, 13, 13),
        ]
        return Gradient(stops: stops.map { location, red, green, blue in
            Gradient.Stop(
                color: Color(.sRGB, red: red / 255, green: green / 255, blue: blue / 255),
                location: location
            )
        })
    }
}
