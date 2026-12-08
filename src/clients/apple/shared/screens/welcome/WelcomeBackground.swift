import SwiftUI

struct WelcomeBackground: View {
    @Environment(\.colorScheme) private var color_scheme

    var body: some View {
        ZStack {
            AppBackground()

            Canvas { context, size in
                let dark = color_scheme == .dark
                let center = CGPoint(x: size.width / 2, y: size.height * 0.39)
                let radius = min(size.width * 1.06, size.height * 0.49)
                let wash = dark ? charcoal_light : Gradient(colors: [
                    Color(red: 0.52, green: 0.58, blue: 0.65).opacity(0.15),
                    Color.black.opacity(0.025),
                ])

                context.fill(
                    Path(CGRect(origin: .zero, size: size)),
                    with: .radialGradient(wash, center: center, startRadius: 0, endRadius: radius)
                )

                let pitch: CGFloat = 27
                let diameter: CGFloat = 3.5
                let first_x = center.x.truncatingRemainder(dividingBy: pitch) - pitch / 2 - diameter / 2
                var dots = Path()
                for y in stride(from: -diameter, to: size.height, by: pitch) {
                    for x in stride(from: first_x, to: size.width + diameter, by: pitch) {
                        dots.addEllipse(in: CGRect(x: x, y: y, width: diameter, height: diameter))
                    }
                }

                let ink = dark ? Color.white : Color.black
                context.fill(dots, with: .color(ink.opacity(dark ? 0.031 : 0.04)))
            }
            .allowsHitTesting(false)
        }
        .ignoresSafeArea()
        #if os(iOS)
        .allowsHitTesting(false)
        #endif
        .accessibilityHidden(true)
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
