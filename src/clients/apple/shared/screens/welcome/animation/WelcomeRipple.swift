import Foundation

struct WelcomeRipple {
    let center: CGPoint
    let radius: Float
    let strength: Float

    // The workspace becomes fully visible just behind the displaced dots.
    static let wake_width: Float = 120

    static func nod(timing: WelcomeTiming, bounds: CGRect, scale: Float) -> [WelcomeRipple] {
        let time = timing.since_nod
        let duration = WelcomeTiming.ripple_duration
        guard time > -0.061, time < duration else { return [] }

        let center = CGPoint(x: bounds.midX, y: bounds.midY + CGFloat(WelcomeTiming.nod_depth))
        let corner = Float(hypot(bounds.width / 2, center.y - bounds.minY))
        let start = 118 * scale
        let travel = duration * (617 - 133 * duration)
        // Keep the original impulse. Extend the far end to clear wide Mac windows.
        let extra = max(0, corner + wake_width - start - travel * scale)
        let radius = start + time * (617 - 133 * time) * scale
        let stretch = WelcomeTiming.smooth(time, from: 0, to: duration)

        return [WelcomeRipple(
            center: center,
            radius: radius + extra * stretch,
            strength: WelcomeTiming.gesture(time, rise: -0.061...0, fall: 0.29...duration)
        )]
    }
}
