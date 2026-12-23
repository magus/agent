import simd

/// A sphere stores its center and radius in the original 201.2-point tile.
struct WelcomePose {
    var head: SIMD4<Float> = [0, 12, 0, 38]
    var antenna: SIMD4<Float> = [0, -66, 0, 20.3]
    var left: SIMD4<Float> = [-66.7, 48, 0, 19.4]
    var right: SIMD4<Float> = [66.7, 48, 0, 19.4]
    var gaze: SIMD2<Float> = .zero
    var roll: Float = 0
    var eyes: Float = 1
    var smile: Float = 0
    var join: Float = 1
    var light: Float = 0
    var tile: Float = 1

    init(timing: WelcomeTiming) {
        let seconds = timing.seconds
        let greeting = seconds - 1.2
        let nod = timing.since_nod

        if seconds < 1.94 {
            gather(at: seconds)
        }
        if seconds > 1.64 {
            wave(at: greeting, nod: nod, blend: WelcomeTiming.smooth(seconds, from: 1.64, to: 1.94))
        }

        light += 0.37 * WelcomeTiming.bell(seconds - 1.153, width: 0.113)
        light += 0.72 * timing.rise * (1 - timing.rise)

        guard timing.show_choices else { return }
        let follow = WelcomeTiming.gesture(nod, rise: 0...0.22, fall: 1.14...1.87)
        gaze.y += (4.6 - gaze.y) * follow
        gaze.x += 2.6 * follow * cos((nod - 0.278) * 4.8)
    }

    init(gaze: SIMD2<Float>, tap: Float, blink: Float) {
        self.gaze = gaze
        head.lowHalf += gaze * 0.95
        antenna.lowHalf += gaze * 1.39
        left.lowHalf += gaze * 0.39
        right.lowHalf += gaze * 0.39
        roll = 0.02 * gaze.x

        let press = WelcomeTiming.bell(tap - 0.07, width: 0.064)
        let spring = WelcomeTiming.bell(tap - 0.247, width: 0.093)
        let settle = WelcomeTiming.bell(tap - 0.458, width: 0.08)
        let hand = 7 * press - 5 * spring
        let height = 5 * press - 15 * spring + 2 * settle

        antenna.y += 26 * press - 13 * spring + 6 * settle - 1.6 * WelcomeTiming.bell(tap - 0.61, width: 0.067)
        head.y += 9 * press - 9 * spring + 3.2 * settle
        left.lowHalf += [-hand, height]
        right.lowHalf += [hand, height]
        eyes = 1 - max(WelcomeTiming.bell(tap - 0.06, width: 0.054), blink)
        smile = WelcomeTiming.gesture(tap, rise: 0.07...0.18, fall: 0.48...0.72)
        light = 0.02 * simd_length(gaze) + 0.53 * spring
    }

    private mutating func gather(at seconds: Float) {
        let time = (seconds - 0.46) * 1.36
        join = WelcomeTiming.smooth(time, from: 1.09, to: 1.33)
        tile = WelcomeTiming.interaction((time - 1.26) / 0.62)
        eyes = WelcomeTiming.interaction((time - 1.45) / 0.4)
        light = 0.56 * WelcomeTiming.bell(time - 1.25, width: 0.4)

        if seconds < WelcomeOrbit.end {
            let path_list = WelcomeOrbit.path_list
            head.y = 0
            // Ease the center pearl in from nothing. A faster start would look like a pop.
            let entrance = WelcomeTiming.glide((seconds + WelcomeOrbit.approach) / 0.4)
            head.w = 29 * entrance + 15 * WelcomeTiming.smooth(seconds, from: 1.055, to: 1.244)
            antenna = path_list[0].sphere(at: seconds)
            left = path_list[1].sphere(at: seconds)
            right = path_list[2].sphere(at: seconds)
            return
        }

        let pop = WelcomeTiming.smooth(time, from: 1.13, to: 1.61)
        let rebound = WelcomeTiming.bell(time - 1.635, width: 0.14)
        let opening = pop + 0.095 * rebound - 0.038 * WelcomeTiming.bell(time - 1.85, width: 0.125)
        let tip = WelcomeTiming.smooth(time, from: 1.18, to: 1.7)
            + 0.11 * WelcomeTiming.bell(time - 1.72, width: 0.1)
            - 0.035 * WelcomeTiming.bell(time - 1.92, width: 0.11)

        head.y = 12 * pop + 4 * WelcomeTiming.bell(time - 1.79, width: 0.117)
        head.w += 6 * (1 - pop) - 3 * rebound
        antenna.lowHalf = head.lowHalf + [0, -78 * tip]
        left.lowHalf = head.lowHalf + SIMD2(-66.7, 36) * opening
        right.lowHalf = head.lowHalf + SIMD2(66.7, 36) * opening
        antenna.w *= 0.88 + 0.12 * pop
        left.w *= 0.88 + 0.12 * pop
        right.w = left.w
    }

    private mutating func wave(at time: Float, nod: Float, blend: Float) {
        let lean = Self.lean(at: time)
        let raise = Self.raise(at: time)
        let wave = Self.swing(at: time)
        // The antenna follows the body a little late.
        let late = time - 0.06
        let drag = Self.lean(at: late)
        let whip = Self.swing(at: late)
        // Pull the hand toward the head at both ends of the wave so it swings on an arc.
        let arc = wave * wave
        let land = WelcomeTiming.bell(time - 2.01, width: 0.109)
        let glance = WelcomeTiming.gesture(nod, rise: -0.19...0, fall: 0.16...0.46)
        let bow = WelcomeTiming.bell(nod, width: 0.136)
        let wake = WelcomeTiming.bell(time - 0.51, width: 0.126)

        let head_y = 12 - 8 * wake + 2.5 * WelcomeTiming.bell(time - 0.7, width: 0.1) - 5 * lean
        let tip_x = 9 * wake - 24 * drag + 4 * whip + 3 * land
        let tip_y = -66 - 11 * wake + 7 * WelcomeTiming.bell(time - 0.71, width: 0.14) - 4 * drag
        let hand_x = 66.7 + 5 * wake + raise + 17 * wave - 3.4 * arc
        let hand_y = 48 - 4 * wake - 94 * raise + 22 * wave + 2.2 * arc + 6 * land

        head += (SIMD4(-11 * lean + 1.7 * wave, head_y + 1.3 * land + 6.75 * bow, 0, 38) - head) * blend
        antenna += (SIMD4(tip_x, tip_y + 2 * land + 11 * bow, 0, 20.3) - antenna) * blend
        left += (SIMD4(-66.7 - 3 * wake - 6 * lean, 48 - 3 * wake + 3 * lean, 0, 19.4) - left) * blend
        right += (SIMD4(hand_x, hand_y, 2.4 * raise, 19.4 + 4 * raise) - right) * blend

        roll = (-0.15 * lean + 0.034 * wave) * blend
        gaze = SIMD2(3 * lean, -1.8 * wake + 5.7 * glance) * blend
        eyes += (1 - WelcomeTiming.bell(time - 1.88, width: 0.055) - eyes) * blend
        smile = WelcomeTiming.gesture(time, rise: 0.86...1.01, fall: 1.52...1.71)
        light += (0.23 * wake + 0.24 * raise - light) * blend
    }

    private static func lean(at time: Float) -> Float {
        WelcomeTiming.gesture(time, rise: 0.58...1.04, fall: 1.59...2.17)
    }

    private static func raise(at time: Float) -> Float {
        WelcomeTiming.gesture(time, rise: 0.68...1.03, fall: 1.57...1.99)
    }

    private static func swing(at time: Float) -> Float {
        sin(15.5 * (time - 0.94)) * raise(at: time)
    }
}
