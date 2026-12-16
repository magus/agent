import Foundation

/// One clock for the nod and its two endings.
struct WelcomeTiming {
    static let nod: Float = 3.47
    static let duration: Float = nod + 2.305
    static let ripple_duration: Float = 0.79
    static let burst: ClosedRange<Float> = 1.072...2.24
    static let landing = SIMD2<Float>(1.025, 1.305)
    static let flight_trail: Float = 0.41
    static let nod_depth: Float = 3.5

    let seconds: Float
    let since_nod: Float
    let show_choices: Bool
    let rise: Float
    let tile_scale: Float
    let orbit_angle: Float

    init(seconds: Float, show_choices: Bool = true, orbit_angle: Float = 0) {
        self.orbit_angle = orbit_angle
        self.seconds = seconds
        self.show_choices = show_choices
        since_nod = seconds - Self.nod
        let travel = Self.interaction(since_nod / Self.ripple_duration)
        rise = show_choices ? travel : 0
        tile_scale = show_choices ? 1 : 1 - 0.06 * travel
    }

    var dip: Float {
        let down = Self.bell(show_choices ? min(0, since_nod) : since_nod, width: 0.136)
        return Self.nod_depth * down * Self.smooth(since_nod, from: -0.32, to: -0.20)
    }

    var title_opacity: Double {
        #if os(macOS)
        let start: Float = 0.055
        #else
        let start: Float = 0.2
        #endif
        return Double(Self.smooth(rise, from: start, to: 0.76))
    }

    var title_blur: CGFloat {
        2.4 * CGFloat(1 - Self.smooth(rise, from: 0.15, to: 0.72))
    }

    var label: CGFloat {
        CGFloat(Self.glide((since_nod - 1.416) / 0.58))
    }

    func expansion(primary: Bool) -> Float {
        let start: Float = primary ? 0.96 : 1.14
        let duration: Float = primary ? 1.09 : 1.03
        return Self.glide((since_nod - start) / duration)
    }

    func width(of frame: CGRect, primary: Bool) -> CGFloat {
        let open = CGFloat(expansion(primary: primary))
        return frame.height + (frame.width - frame.height) * open
    }

    func finish(primary: Bool) -> Float {
        Self.glide((since_nod - (primary ? 1.96 : 2.07)) / 0.235)
    }

    // Sample the app's .interaction cubic Bézier, including its fast first 80 ms.
    static func interaction(_ time: Float) -> Float {
        if time <= 0 { return 0 }
        if time >= 1 { return 1 }

        var low: Float = 0
        var high: Float = 1
        for _ in 0..<16 {
            let u = (low + high) / 2
            let x = 0.6 * u * (1 - u) * (1 - u) + u * u * u
            if x < time { low = u } else { high = u }
        }

        return 1 - (1 - high) * (1 - high) * (1 - 0.4 * high)
    }

    static func smooth(_ time: Float, from start: Float, to end: Float) -> Float {
        let u = min(1, max(0, (time - start) / (end - start)))
        return u * u * (3 - 2 * u)
    }

    static func gesture(_ time: Float, rise: ClosedRange<Float>, fall: ClosedRange<Float>) -> Float {
        let enter = smooth(time, from: rise.lowerBound, to: rise.upperBound)
        let leave = smooth(time, from: fall.lowerBound, to: fall.upperBound)
        return enter * (1 - leave)
    }

    // Use zero velocity and acceleration at both ends of the pearl stretch and label rise.
    static func glide(_ time: Float) -> Float {
        let u = min(1, max(0, time))
        return u * u * u * (10 + u * (6 * u - 15))
    }

    static func bell(_ time: Float, width: Float) -> Float {
        let u = time / width
        return exp(-u * u)
    }
}
