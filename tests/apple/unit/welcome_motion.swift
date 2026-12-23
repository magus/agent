import Foundation
import MetalKit
import simd

@main
enum WelcomeMotionTests {
    static func main() throws {
        orbit_and_greeting()
        slow_lookup()
        nod_and_lift()
        nod_and_reveal()
        gestures()
        try render_greeting()
        print("Welcome motion passed")
    }

    private static func orbit_and_greeting() {
        for size in [CGSize(width: 390, height: 844), CGSize(width: 1440, height: 900)] {
            var viewport = layout
            viewport.bounds.size = size
            let start = scene(-WelcomeOrbit.approach, layout: viewport)
            let pose = start.pose
            let half = start.size / (2 * start.scale)
            precondition(pose.antenna.x + pose.antenna.w < -half.x)
            precondition(pose.left.y + pose.left.w < -half.y)
            precondition(pose.right.x - pose.right.w > half.x)

            let near = scene(-0.001, layout: viewport).pose
            let joined = scene(0, layout: viewport).pose
            let next = scene(0.001, layout: viewport).pose
            let incoming = joined.antenna - near.antenna
            let outgoing = next.antenna - joined.antenna
            precondition(simd_length(incoming - outgoing) < 0.01)
        }

        let opening = WelcomePose(timing: WelcomeTiming(seconds: 0))
        let tip_list = [opening.antenna, opening.left, opening.right]
        let radius_list = tip_list.map { Int(simd_length($0.lowHalf).rounded()) }
        precondition(radius_list == [146, 114, 133])

        let collision = WelcomePose(timing: WelcomeTiming(seconds: 1.26))
        for tip in [collision.antenna, collision.left, collision.right] {
            precondition(simd_length(tip.lowHalf) + tip.w < collision.head.w)
        }
        let wave = WelcomePose(timing: WelcomeTiming(seconds: 2.4))
        precondition(wave.right.y < wave.head.y && wave.smile == 1)
    }

    private static func slow_lookup() {
        let fast = WelcomePlayback(started: 0, destination: .workspace)
        var early = WelcomePlayback(started: 0, destination: .checking)
        early.resolve(.workspace, at: 0.7)
        precondition(early.deadline == fast.deadline)
        precondition(early.timing(at: 1).orbit_angle == 0)
        precondition(abs(fast.deadline! - 4.78) < 0.001)

        for result in [WelcomeDestination.workspace, .choices] {
            var playback = WelcomePlayback(started: 0, destination: .checking)
            precondition(playback.deadline == nil)

            // Wait past both original endings. The pearls keep moving on the same orbit.
            let first = playback.timing(at: 4)
            let waiting = playback.timing(at: 8)
            let before = scene(timing: first).pose
            let after = scene(timing: waiting).pose
            for (a, b) in [(before.antenna, after.antenna), (before.left, after.left), (before.right, after.right)] {
                precondition(simd_distance(a.lowHalf, b.lowHalf) > 50)
                precondition(abs(simd_length(a.lowHalf) - simd_length(b.lowHalf)) < 0.001)
            }
            precondition(abs(first.seconds - waiting.seconds) < 0.0001)
            precondition(waiting.seconds < WelcomeTiming.burst.lowerBound)
            precondition(!waiting.show_choices && waiting.label == 0)

            playback.resolve(result, at: 8)
            let released = playback.timing(at: 8)
            precondition(waiting.seconds == released.seconds)
            precondition(waiting.orbit_angle == released.orbit_angle)
            let next = playback.timing(at: 8.001)
            precondition(abs(next.orbit_angle - released.orbit_angle) < 0.003)
            precondition(next.seconds >= released.seconds)

            // A second notification must not restart the clock or switch endings.
            playback.resolve(result == .workspace ? .choices : .workspace, at: 8.5)
            let collision = playback.timing(at: 8.9)
            precondition(WelcomeTiming.burst.contains(collision.seconds))
            let nod = playback.timing(at: 8 + Double(WelcomeTiming.nod - WelcomeOrbit.trail_duration))
            precondition(abs(nod.since_nod) < 0.0001)
            let end = playback.timing(at: playback.deadline!)
            precondition(end.show_choices == (result == .choices))
            if result == .workspace {
                precondition(abs(end.since_nod - WelcomeTiming.ripple_duration) < 0.0001)
            } else {
                precondition(abs(end.seconds - WelcomeTiming.duration) < 0.0001)
            }
        }
    }

    private static func nod_and_lift() {
        let nod = scene(3.47)
        precondition(nod.center == SIMD2(195, 425.5))
        precondition(nod.pose.head.y > scene(3.40).pose.head.y)
        precondition(nod.pose.head.y > scene(3.54).pose.head.y)

        let rising = WelcomeTiming(seconds: 3.55)
        precondition(abs(rising.rise - 0.5) < 0.01)
        let ripple = WelcomeRipple.nod(timing: rising, bounds: layout.bounds, scale: 1)
        precondition(ripple.first?.center.y == 425.5)
        precondition(rising.title_opacity > 0 && rising.title_opacity < 1)
        precondition(scene(4.26).center == SIMD2(195, 313))

        let opening = scene(5.0)
        precondition(opening.expansion.x > opening.expansion.y && opening.expansion.y > 0)
        let rest = scene(WelcomeTiming.duration)
        precondition(rest.finish == SIMD2(1, 1) && rest.pose.tile == 1)
        precondition(rest.create == SIMD4(195, 687, 160, 29))
        precondition(rest.join == SIMD4(195, 757, 160, 29))
    }

    private static func nod_and_reveal() {
        let nod = WelcomeTiming.nod
        let start = scene(nod, show_choices: false)
        let first_launch = scene(nod)
        precondition(start.center == first_launch.center)
        precondition(start.pose.head == first_launch.pose.head)
        precondition(start.pose.antenna == first_launch.pose.antenna)
        precondition(start.scale == first_launch.scale)

        let middle = nod + WelcomeTiming.ripple_duration / 2
        let timing = WelcomeTiming(seconds: middle, show_choices: false)
        let reveal = scene(middle, show_choices: false)
        precondition(timing.title_opacity == 0 && timing.rise == 0)
        precondition(reveal.center.x == 195 && abs(reveal.center.y - 422) < 0.1)
        precondition(reveal.scale < start.scale && reveal.scale >= 0.94 * start.scale)
        precondition(reveal.pose.gaze.x == 0)

        let size_list = [layout.bounds.size, CGSize(width: 1440, height: 900), CGSize(width: 2560, height: 600)]
        for size in size_list {
            let bounds = CGRect(origin: .zero, size: size)
            let scale = Float(min(size.width * 0.516, size.height * 0.31, 256) / 201.2)
            var radius: Float = 0
            for frame in 0..<100 {
                let seconds = nod + WelcomeTiming.ripple_duration * Float(frame) / 100
                let choices = WelcomeTiming(seconds: seconds)
                let workspace = WelcomeTiming(seconds: seconds, show_choices: false)
                let lift = WelcomeRipple.nod(timing: choices, bounds: bounds, scale: scale)[0]
                let reveal = WelcomeRipple.nod(timing: workspace, bounds: bounds, scale: scale)[0]
                precondition(lift.center == reveal.center && lift.radius == reveal.radius)
                precondition(lift.strength == reveal.strength)
                precondition(reveal.radius > radius)
                radius = reveal.radius
            }
            let corner = Float(hypot(size.width / 2, size.height / 2 + 3.5))
            precondition(radius - WelcomeRipple.wake_width > corner - 6)
        }
    }

    private static func gestures() {
        let icon = CGRect(x: 100, y: 200, width: 200, height: 200)
        let point = CGPoint(x: 350, y: 180)
        let tip = CGPoint(x: 200, y: 234)
        var touch = WelcomeTouch()

        touch.move(to: point, at: 0, icon: icon)
        let active = touch.response(at: 0.12, icon: icon)
        precondition(active.gaze.x > 0 && active.gaze.y < 0)
        precondition(active.ripple_list.first?.center == point)
        touch.end(at: tip, time: 0.15, icon: icon)
        precondition(touch.tap == nil)

        let before = touch.response(at: 0.25, icon: icon)
        touch.move(to: tip, at: 0.25, icon: icon)
        let after = touch.response(at: 0.25, icon: icon)
        precondition(after.gaze == before.gaze)
        touch.move(to: point, at: 0.3, icon: icon)
        touch.end(at: tip, time: 0.4, icon: icon)
        precondition(touch.tap == nil)

        touch.move(to: tip, at: 1.5, icon: icon)
        touch.end(at: tip, time: 1.6, icon: icon)
        precondition(touch.tap == 1.6)
        let spring = touch.response(at: 1.85, icon: icon)
        let pose = WelcomePose(gaze: spring.gaze, tap: spring.tap, blink: spring.blink)
        precondition(pose.smile == 1 && pose.antenna.y < -66)

        let settled = touch.response(at: 2.8, icon: icon)
        precondition(settled.gaze == .zero && settled.ripple_list.isEmpty)
    }

    // Keep the entire tile visible while the native buttons take over from the pearls.
    private static func render_greeting() throws {
        guard let device = MTLCreateSystemDefaultDevice() else { return }
        let source_path = "src/clients/apple/shared/screens/welcome/rendering/WelcomeShaders.metal"
        let source = try String(contentsOfFile: source_path, encoding: .utf8)
        let renderer = try WelcomeRenderer(device: device, source: source)
        try check_still(renderer)
        let texture = render_target(device, size: layout.bounds.size)

        func draw(
            at seconds: Float,
            show_choices: Bool = true,
            light_mode: Bool = false,
            response: WelcomeResponse? = nil,
            ripple_list: [WelcomeRipple] = []
        ) throws {
            let frame = scene(seconds, show_choices: show_choices, light_mode: light_mode, response: response)
            let commands = try renderer.draw(scene: frame, ripple_list: ripple_list, into: texture)
            commands.commit()
            commands.waitUntilCompleted()
            if let error = commands.error { throw error }
        }

        func color(x: Int, y: Int) -> SIMD4<UInt8> {
            var pixel = SIMD4<UInt8>.zero
            let region = MTLRegionMake2D(x, y, 1, 1)
            texture.getBytes(&pixel, bytesPerRow: 4, from: region, mipmapLevel: 0)
            return pixel
        }

        func alpha(x: Int, y: Int) -> UInt8 {
            color(x: x, y: y).w
        }

        // The center pearl grows in as the other three cross the edges.
        try draw(at: -WelcomeOrbit.approach)
        precondition(alpha(x: 195, y: 422) == 0)
        precondition(alpha(x: 124, y: 295) == 0)
        try draw(at: -0.38)
        let entering = scene(-0.38)
        let top = entering.center + entering.pose.left.lowHalf * entering.scale
        precondition(entering.pose.left.y < -210)
        precondition(alpha(x: Int(top.x), y: Int(top.y)) == 255)

        try draw(at: 0)
        precondition(alpha(x: 195, y: 422) == 255)
        precondition(alpha(x: 195, y: 313) == 0)

        // On white, each pearl casts a soft shadow below it and none above.
        try draw(at: 0.5, light_mode: true)
        precondition(alpha(x: 195, y: 389) < 16)
        precondition(alpha(x: 195, y: 455) > 32)

        // Create turns black through bronze. Red stays well above blue halfway there.
        try draw(at: WelcomeTiming.nod + WelcomeTiming.landing.x + 0.25, light_mode: true)
        let bronze = color(x: 195, y: 687)
        precondition(Int(bronze.z) - Int(bronze.x) > 40)

        // The two endings share every pixel up to and including the nod.
        for time in [WelcomeTiming.nod - 0.02, WelcomeTiming.nod] {
            let timing = WelcomeTiming(seconds: time)
            let wave = WelcomeRipple.nod(timing: timing, bounds: layout.bounds, scale: layout.scale)
            try draw(at: time, ripple_list: wave)
            let first_launch = pixels(texture)
            try draw(at: time, show_choices: false, ripple_list: wave)
            precondition(pixels(texture) == first_launch)
        }

        // The rim submerges before the raised porcelain at the center.
        try draw(at: WelcomeTiming.nod + 0.28, show_choices: false)
        precondition(alpha(x: 113, y: 374) < 32)
        precondition(alpha(x: 195, y: 440) == 255)

        // Sample both flight paths with the ripple off to isolate the pearls and trails.
        let flight = WelcomeTiming.nod + 0.4
        try draw(at: flight)
        precondition(alpha(x: 48, y: 510) == 255)
        precondition(alpha(x: 329, y: 521) == 255)
        try draw(at: flight, show_choices: false)
        precondition(alpha(x: 48, y: 510) == 0)
        precondition(alpha(x: 329, y: 521) == 0)
        try draw(at: WelcomeTiming.nod + 0.53, show_choices: false)
        precondition(pixels(texture).allSatisfy { $0 == 0 })

        try draw(at: 5.3)
        precondition(alpha(x: 195, y: 313) == 255)
        precondition(alpha(x: 195, y: 687) == 255)
        precondition(alpha(x: 195, y: 757) == 255)

        func icon_pixels() -> [UInt8] {
            // Include the rounded corners and the full drop shadow.
            let region = MTLRegionMake2D(65, 183, 260, 260)
            var pixels = [UInt8](repeating: 0, count: 260 * 260 * 4)
            texture.getBytes(&pixels, bytesPerRow: 260 * 4, from: region, mipmapLevel: 0)
            return pixels
        }

        let end = WelcomeTiming.duration
        try draw(at: end)
        let idle = icon_pixels()
        precondition(alpha(x: 195, y: 313) == 255)
        precondition(alpha(x: 137, y: 250) == 255)
        precondition(alpha(x: 195, y: 416) > 0)
        precondition(alpha(x: 195, y: 477) == 0)
        precondition(alpha(x: 195, y: 687) == 0)
        precondition(alpha(x: 195, y: 757) == 0)

        try draw(at: end - 0.35)
        precondition(icon_pixels() == idle)

        var touch = WelcomeTouch()
        let point = CGPoint(x: 195, y: 247)
        touch.move(to: point, at: 0, icon: layout.icon)
        try draw(at: end, response: touch.response(at: 0, icon: layout.icon))
        precondition(icon_pixels() == idle)

        touch.end(at: point, time: 0.1, icon: layout.icon)
        try draw(at: end, response: touch.response(at: 0.35, icon: layout.icon))
        precondition(icon_pixels() != idle)
        try draw(at: end, response: touch.response(at: 1.26, icon: layout.icon))
        precondition(icon_pixels() == idle)

        let pulse = WelcomeRipple(center: CGPoint(x: 95, y: 70), radius: 100, strength: 1)
        try draw(at: WelcomeTiming.duration, ripple_list: [pulse])
        precondition(alpha(x: 195, y: 70) > 0)
        precondition(alpha(x: 95, y: 70) == 0)
    }

    private static func check_still(_ renderer: WelcomeRenderer) throws {
        let url = URL(fileURLWithPath: "assets/Agent.xcassets/WelcomeStill.imageset/still.png")
        let loader = MTKTextureLoader(device: renderer.device)
        let still = try loader.newTexture(
            URL: url,
            options: [.SRGB: false, .textureStorageMode: MTLStorageMode.shared.rawValue]
        )
        precondition(still.width == 640 && still.height == 640 && still.pixelFormat == .bgra8Unorm)

        let bounds = CGRect(x: 0, y: 0, width: 640, height: 640)
        let layout = WelcomeLayout(bounds: bounds, icon: bounds.insetBy(dx: 64, dy: 64))
        let frame = scene(WelcomeTiming.duration, layout: layout)
        let texture = render_target(renderer.device, size: bounds.size)
        let commands = try renderer.draw(scene: frame, into: texture)
        commands.commit()
        commands.waitUntilCompleted()
        if let error = commands.error { throw error }

        // PNG stores straight color. Metal multiplies each color by its opacity.
        var saved = pixels(still)
        for offset in stride(from: 0, to: saved.count, by: 4) {
            let alpha = Int(saved[offset + 3])
            if alpha == 255 { continue }

            for channel in offset..<(offset + 3) {
                saved[channel] = UInt8((Int(saved[channel]) * alpha + 127) / 255)
            }
        }
        precondition(pixels(texture) == saved, "WelcomeStill does not match the final Metal frame")
    }

    private static func render_target(_ device: MTLDevice, size: CGSize) -> MTLTexture {
        let descriptor = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .bgra8Unorm,
            width: Int(size.width),
            height: Int(size.height),
            mipmapped: false
        )
        descriptor.usage = .renderTarget
        descriptor.storageMode = .shared
        return device.makeTexture(descriptor: descriptor)!
    }

    private static func pixels(_ texture: MTLTexture) -> [UInt8] {
        let region = MTLRegionMake2D(0, 0, texture.width, texture.height)
        var bytes = [UInt8](repeating: 0, count: texture.width * texture.height * 4)
        texture.getBytes(&bytes, bytesPerRow: texture.width * 4, from: region, mipmapLevel: 0)
        return bytes
    }

    private static let layout = WelcomeLayout(
        bounds: CGRect(x: 0, y: 0, width: 390, height: 844),
        icon: CGRect(x: 94.4, y: 212.4, width: 201.2, height: 201.2),
        create: CGRect(x: 35, y: 658, width: 320, height: 58),
        join: CGRect(x: 35, y: 728, width: 320, height: 58)
    )

    private static func scene(
        _ seconds: Float,
        layout: WelcomeLayout = layout,
        show_choices: Bool = true,
        light_mode: Bool = false,
        response: WelcomeResponse? = nil
    ) -> WelcomeScene {
        scene(
            timing: WelcomeTiming(seconds: seconds, show_choices: show_choices),
            layout: layout,
            light_mode: light_mode,
            response: response
        )
    }

    private static func scene(
        timing: WelcomeTiming,
        layout: WelcomeLayout = layout,
        light_mode: Bool = false,
        response: WelcomeResponse? = nil
    ) -> WelcomeScene {
        WelcomeScene(
            layout: layout,
            timing: timing,
            response: response,
            light_mode: light_mode,
            display_scale: 1
        )
    }
}
