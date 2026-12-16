import Foundation
import simd

/// Retain only recent contacts. A new drag picks up the current gaze and can
/// overlap a fading ring without restarting the greeting.
struct WelcomeTouch {
    private var start: TimeInterval = 0
    private(set) var release: TimeInterval?
    private(set) var tap: TimeInterval?
    private var origin: CGPoint = .zero
    private var dragged = false
    private var gaze: SIMD2<Float> = .zero
    private var gaze_target: SIMD2<Float> = .zero
    private var gaze_time: TimeInterval = 0
    private var trail: [Contact] = []
    private var ring_list: [Contact] = []

    mutating func move(to point: CGPoint, at now: TimeInterval, icon: CGRect) {
        gaze = current_gaze(at: now)
        gaze_time = now

        if release != nil || trail.isEmpty {
            start = now
            release = nil
            origin = point
            dragged = false
            trail.removeAll(keepingCapacity: true)
            if !icon.contains(point) { ripple(from: point, at: now) }
        }

        if moved_away(from: origin, to: point) { dragged = true }

        let direction = SIMD2(Float(point.x - icon.midX), Float(point.y - icon.midY))
        gaze_target = 9 * direction / max(24, simd_length(direction))

        if let last = trail.last, now - last.time < 0.04 {
            trail[trail.count - 1].point = point
        } else {
            trail.append(Contact(point: point, time: now))
            if trail.count > 10 { trail.removeFirst() }
        }
    }

    mutating func end(at point: CGPoint, time: TimeInterval, icon: CGRect) {
        dragged = dragged || moved_away(from: origin, to: point)
        let tapped = !dragged && icon.contains(origin) && icon.contains(point)
        release = time
        if tapped {
            tap = time
            let tip = CGPoint(x: icon.midX, y: icon.midY - icon.height * 66 / 201.2)
            ripple(from: tip, at: time + 0.185)
        } else if dragged {
            ripple(from: point, at: time)
        }
    }

    func response(at now: TimeInterval, icon: CGRect) -> WelcomeResponse {
        let after = Float(now - (release ?? now))
        let since_tap = tap.map { Float(now - $0) } ?? 10
        let blink = since_tap < 1 ? 0 : WelcomeTiming.bell(after - hold - 0.22, width: 0.054)
        var ripple_list = ring_list.compactMap { contact -> WelcomeRipple? in
            let elapsed = Float(now - contact.time)
            guard elapsed >= 0, elapsed < 0.96 else { return nil }
            return WelcomeRipple(
                center: contact.point,
                radius: elapsed * (625 - 142 * elapsed),
                strength: 1 - WelcomeTiming.smooth(elapsed, from: 0.141, to: 0.96)
            )
        }

        for contact in trail where !icon.contains(contact.point) {
            let step = Float(now - contact.time) / 0.052
            if step > 9 { continue }
            let fade = 1 - step * 0.107
            ripple_list.append(WelcomeRipple(
                center: contact.point,
                radius: 31 + 4.2 * step,
                strength: 0.29 * fade * fade
            ))
        }

        return WelcomeResponse(
            gaze: current_gaze(at: now),
            tap: since_tap,
            blink: blink,
            ripple_list: ripple_list
        )
    }

    private func moved_away(from origin: CGPoint, to point: CGPoint) -> Bool {
        hypot(point.x - origin.x, point.y - origin.y) > 8
    }

    private var hold: Float {
        guard let release else { return 0 }
        return max(0, 0.42 - Float(release - start))
    }

    private func current_gaze(at time: TimeInterval) -> SIMD2<Float> {
        let elapsed = Float(time - gaze_time)
        let look = gaze + (gaze_target - gaze) * (1 - exp(-elapsed / 0.053))
        let after = Float(time - (release ?? time))
        return look * (1 - WelcomeTiming.smooth(after, from: hold, to: hold + 0.34))
    }

    private mutating func ripple(from point: CGPoint, at time: TimeInterval) {
        ring_list.removeAll { time - $0.time > 1 }
        if ring_list.count >= 4 { ring_list.removeFirst() }
        ring_list.append(Contact(point: point, time: time))
    }

    private struct Contact {
        var point: CGPoint
        let time: TimeInterval
    }
}

struct WelcomeResponse {
    let gaze: SIMD2<Float>
    let tap: Float
    let blink: Float
    let ripple_list: [WelcomeRipple]
}
