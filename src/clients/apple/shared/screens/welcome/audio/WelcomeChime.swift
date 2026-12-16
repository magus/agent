import AVFoundation

/// Two ceramic notes, synthesized once from the same resonances as the touch study.
actor WelcomeChime {
    private var engine: AVAudioEngine?
    private let sound: AVAudioPCMBuffer

    init?() {
        guard let format = AVAudioFormat(standardFormatWithSampleRate: 48_000, channels: 1),
            let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: 40_320),
            let samples = buffer.floatChannelData?[0]
        else { return nil }
        buffer.frameLength = buffer.frameCapacity
        samples.update(repeating: 0, count: Int(buffer.frameLength))

        Self.note(samples, frequency: 815, gain: 0.33, length: 0.79)
        Self.note(samples + 11_520, frequency: 1221, gain: 0.13, length: 0.81)
        sound = buffer
    }

    func play() async {
        guard !Task.isCancelled else { return }
        stop()

        do {
            let current = try start()
            engine = current

            // Let the second note decay. A new tap owns its own playback.
            try? await Task.sleep(for: .seconds(0.92))
            if engine === current { stop() }
        } catch {
            NSLog("Could not play antenna chime: %@", error.localizedDescription)
        }
    }

    private func start() throws -> AVAudioEngine {
        #if os(iOS)
        try AVAudioSession.sharedInstance().setCategory(.ambient)
        #endif
        let engine = AVAudioEngine()
        let player = AVAudioPlayerNode()
        engine.attach(player)
        engine.connect(player, to: engine.mainMixerNode, format: sound.format)
        try engine.start()
        player.scheduleBuffer(sound, at: nil, options: .interrupts, completionHandler: nil)
        player.play()
        return engine
    }

    private func stop() {
        guard let engine else { return }
        engine.stop()
        self.engine = nil
        #if os(iOS)
        try? AVAudioSession.sharedInstance().setActive(false)
        #endif
    }

    private static func note(
        _ samples: UnsafeMutablePointer<Float>,
        frequency: Double,
        gain: Double,
        length: Double
    ) {
        let modes = [
            (1.0, 0.61, 0.049), (1.008, 0.24, 0.073), (2.615, 0.24, 0.029),
            (4.431, 0.11, 0.015), (5.318, 0.06, 0.012), (0.36, 0.37, 0.014),
        ]

        for i in 0..<28_800 {
            let time = Double(i) / 48_000
            var sample = 0.135 * sin(time * 542_000 * cos(time * 240_000)) * exp(-680 * time)
            for (ratio, amplitude, decay) in modes {
                let phase = 2 * Double.pi * ratio * frequency * time
                sample += sin(phase) * amplitude * exp(-time / (decay * length))
            }
            let dry = Float(sample * gain * (1 - exp(-time * 6200)))
            samples[i] += dry
            if i + 864 < 28_800 { samples[i + 864] += dry * 0.065 }
            if i + 1488 < 28_800 { samples[i + 1488] += dry * 0.041 }
        }
    }
}
