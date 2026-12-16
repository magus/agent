import CoreGraphics
import simd

/// The Metal surface uses points in the same coordinate space as the measured controls.
/// Keep this layout in sync with Scene in WelcomeShaders.metal.
struct WelcomeScene {
    let pose: WelcomePose
    let size: SIMD2<Float>
    let center: SIMD2<Float>
    let scale: Float
    let pixels_per_point: Float
    let seconds: Float
    let since_nod: Float
    let create: SIMD4<Float>
    let join: SIMD4<Float>
    let expansion: SIMD2<Float>
    let finish: SIMD2<Float>
    let light_mode: Float
    let tap: Float
    let orbit_rate: Float = WelcomeOrbit.rate
    let orbit_lead: Float = WelcomeOrbit.lead
    let orbit_count: UInt32 = UInt32(WelcomeOrbit.path_list[0].sample_list.count)
    var ripple_count: UInt32 = 0
    let show_choices: UInt32
    let entry_curve: SIMD3<Float>
    let orbit_rotation: SIMD2<Float>

    init(
        layout: WelcomeLayout,
        timing: WelcomeTiming,
        response: WelcomeResponse?,
        light_mode: Bool,
        display_scale: CGFloat
    ) {
        let bounds = layout.bounds
        let rest = layout.icon
        let start = SIMD2(Float(bounds.midX), Float(bounds.midY) + timing.dip)
        let end = SIMD2(Float(rest.midX), Float(rest.midY))

        size = [Float(bounds.width), Float(bounds.height)]
        center = start + (end - start) * timing.rise
        scale = layout.scale * timing.tile_scale
        pixels_per_point = Float(display_scale)
        seconds = timing.seconds
        let entering = seconds < WelcomeOrbit.trail_duration
        entry_curve = entering ? WelcomeOrbit.entry_curve(half_size: size / (2 * scale)) : .zero
        orbit_rotation = [cos(timing.orbit_angle), sin(timing.orbit_angle)]
        since_nod = timing.since_nod
        show_choices = timing.show_choices ? 1 : 0
        create = Self.target(layout.create)
        join = Self.target(layout.join)
        expansion = [timing.expansion(primary: true), timing.expansion(primary: false)]
        finish = [timing.finish(primary: true), timing.finish(primary: false)]
        self.light_mode = light_mode ? 1 : 0
        tap = response?.tap ?? 10

        if let response {
            pose = WelcomePose(gaze: response.gaze, tap: response.tap, blink: response.blink)
        } else {
            var greeting = WelcomePose(timing: timing)
            if seconds < 0 {
                let offset = entry_curve * (seconds * seconds)
                greeting.antenna.x += offset.x
                greeting.left.y += offset.y
                greeting.right.x += offset.z
            } else if seconds < WelcomeOrbit.end && timing.orbit_angle != 0 {
                // The trail shader uses the same rotation as the three pearls.
                let turn = simd_float2x2(orbit_rotation, SIMD2(-orbit_rotation.y, orbit_rotation.x))
                greeting.antenna.lowHalf = turn * greeting.antenna.lowHalf
                greeting.left.lowHalf = turn * greeting.left.lowHalf
                greeting.right.lowHalf = turn * greeting.right.lowHalf
            }
            pose = greeting
        }
    }

    private static func target(_ rect: CGRect) -> SIMD4<Float> {
        [Float(rect.midX), Float(rect.midY), Float(rect.width / 2), Float(rect.height / 2)]
    }
}
