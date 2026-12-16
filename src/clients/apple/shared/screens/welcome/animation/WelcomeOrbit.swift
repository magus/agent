import simd

struct WelcomeOrbit {
    static let path_list = [
        WelcomeOrbit(distance: 146, angle: -2.08, speed: 0.953, inward: 34, radius: 16, warmth: 0.22),
        WelcomeOrbit(distance: 114, angle: -0.5, speed: 1.07, inward: -9, radius: 19.2, warmth: 0.81),
        WelcomeOrbit(distance: 133, angle: 1.59, speed: 0.965, inward: 38, radius: 17.8, warmth: 0.63),
    ]

    // Lead into the existing orbit along its tangent. The correction reaches zero
    // with zero velocity, so the pearl never changes speed at the join.
    static let approach: Float = 0.52
    static let trail_duration: Float = 0.288
    static let end: Float = 1.29

    static func entry_curve(half_size: SIMD2<Float>) -> SIMD3<Float> {
        let left = path_list[0].sphere(at: -approach)
        let top = path_list[1].sphere(at: -approach)
        let right = path_list[2].sphere(at: -approach)
        let margin: Float = 44
        let offset = SIMD3(
            min(0, -half_size.x - margin - left.x),
            min(0, -half_size.y - margin - top.y),
            max(0, half_size.x + margin - right.x)
        )
        return offset / (approach * approach)
    }

    // Each sample holds x, y, warmth and trail brightness.
    let sample_list: [SIMD4<Float>]
    let radius: Float

    func sphere(at seconds: Float) -> SIMD4<Float> {
        let index = Self.lead + seconds * Self.rate
        let i = Int(index)
        let sample = sample_list[i] + (sample_list[i + 1] - sample_list[i]) * (index - Float(i))
        return [sample.x, sample.y, 0, radius]
    }

    static let rate: Float = 1200
    // Keep a spare sample before the oldest visible point for interpolation.
    static let lead: Float = ceil((approach + trail_duration) * rate) + 1

    private init(
        distance: Float,
        angle: Float,
        speed: Float,
        inward: Float,
        radius: Float,
        warmth: Float
    ) {
        self.radius = radius

        let radial = SIMD2(cos(angle), sin(angle))
        let tangent = SIMD2(-radial.y, radial.x)
        let start = radial * distance
        let circular_speed = sqrt(Self.attraction(at: start)) * distance
        let initial_velocity = tangent * (speed * circular_speed) - radial * inward

        let first = Int(Self.lead)
        var sample_list = [SIMD4<Float>](repeating: .zero, count: first + Int(1.65 * Self.rate) + 1)
        for i in 0...first {
            let time = Float(i - first) / Self.rate
            let point = start + initial_velocity * time
            sample_list[i] = [point.x, point.y, warmth, 1]
        }

        var position = start
        var velocity = initial_velocity
        var contact: Float = 2
        let step = 1 / Self.rate
        for i in (first + 1)..<sample_list.count {
            let time = Float(i - first) / Self.rate
            let drag = 0.22 + 2.22 * WelcomeTiming.smooth(time, from: 0.4, to: 1.12)
            let acceleration = -position * Self.attraction(at: position) - velocity * drag
            let midpoint = position + velocity * (step / 2)
            let speed = velocity + acceleration * (step / 2)

            velocity -= (midpoint * Self.attraction(at: midpoint) + speed * drag) * step
            position += speed * step

            if simd_length(position) <= radius + 31 { contact = min(contact, time) }
            let absorbed = WelcomeTiming.smooth(time, from: contact, to: contact + 0.155)
            let point = position * (1 - absorbed)
            sample_list[i] = [point.x, point.y, warmth, 1]
        }
        for i in first..<sample_list.count {
            let time = Float(i - first) / Self.rate
            sample_list[i].w = 1 - WelcomeTiming.smooth(time - contact, from: -0.055, to: 0.145)
        }
        self.sample_list = sample_list
    }

    private static func attraction(at point: SIMD2<Float>) -> Float {
        // Give the center a finite radius so acceleration stays bounded at contact.
        let squared = simd_length_squared(point) + 48 * 48
        return 20_000_000 / (squared * sqrt(squared))
    }
}
