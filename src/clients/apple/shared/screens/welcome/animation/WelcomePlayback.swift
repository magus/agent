import Foundation

enum WelcomeDestination { case checking, choices, workspace }

struct WelcomePlayback {
    private let started: TimeInterval
    private var resolved: TimeInterval?
    private var destination = WelcomeDestination.checking

    init(started: TimeInterval, destination: WelcomeDestination) {
        self.started = started
        resolve(destination, at: started)
    }

    mutating func resolve(_ result: WelcomeDestination, at now: TimeInterval) {
        guard resolved == nil, result != .checking else { return }
        destination = result
        resolved = now
    }

    var deadline: TimeInterval? {
        guard let resolved else { return nil }
        let reveal_end = WelcomeTiming.nod + WelcomeTiming.ripple_duration
        let end = destination == .choices ? WelcomeTiming.duration : reveal_end
        return started + Double(WelcomeOrbit.approach + end) + max(0, resolved - orbit_start)
    }

    func timing(at now: TimeInterval) -> WelcomeTiming {
        let elapsed = Float(now - started) - WelcomeOrbit.approach
        let release = max(orbit_start, resolved ?? now)
        let wait = rotation_time(now - orbit_start) - rotation_time(now - release)

        // Continue from the current angle, even if the reply arrives halfway around.
        let radians_per_second: Float = 2.8
        return WelcomeTiming(
            seconds: elapsed - wait,
            show_choices: destination == .choices,
            orbit_angle: wait * radians_per_second
        )
    }

    // Once the entrance trails clear the edges, trade inward motion for rotation.
    private var orbit_start: TimeInterval {
        started + Double(WelcomeOrbit.approach + WelcomeOrbit.trail_duration)
    }

    // Integrate a linear speed ramp so the orbs enter and leave the orbit without a jump.
    private func rotation_time(_ elapsed: TimeInterval) -> Float {
        let t = Float(max(0, elapsed))
        let ramp: Float = 0.24
        if t < ramp { return t * t / (2 * ramp) }
        return t - ramp / 2
    }
}
