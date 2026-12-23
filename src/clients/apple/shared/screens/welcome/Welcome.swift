import SwiftUI

struct Welcome: View {
    enum Action { case create, join }

    let select: (Action) -> Void
    let pending: Action?
    let destination: WelcomeDestination
    let covered: Bool
    @Binding var greeted: Bool

    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @Environment(\.accessibilityVoiceOverEnabled) private var voice_over
    @Environment(\.scenePhase) private var scene_phase
    @Environment(\.displayScale) private var display_scale
    @Environment(\.colorScheme) private var color_scheme
    #if os(macOS)
    @FocusState private var greeting_focused: Bool
    #endif

    @State private var layout = WelcomeLayout()
    @State private var renderer: WelcomeRenderer?
    @State private var playback: WelcomePlayback?
    @State private var touch: WelcomeTouch?
    @State private var chime: WelcomeChime?
    @GestureState private var touching = false

    var body: some View {
        let idle = !greeting && touch == nil

        TimelineView(.animation(minimumInterval: 1 / 60, paused: idle)) { _ in
            let now = CACurrentMediaTime()
            let timing = timing(at: now)
            let response = touch?.response(at: now, icon: layout.icon)
            let ripple_list = response?.ripple_list ?? WelcomeRipple.nod(
                timing: timing, bounds: layout.bounds, scale: layout.scale
            )

            WelcomeContent(
                timing: timing,
                create: create,
                join: join,
                pending: pending != nil,
                checking: !greeting && destination == .checking,
                show_fallback: renderer == nil && !greeting,
                layout: $layout
            )
            .background {
                WelcomeBackground(
                    ripple_list: ripple_list,
                    reveal_workspace: !timing.show_choices && timing.since_nod > 0
                )
                .overlay { interaction }
                .ignoresSafeArea()
            }
            .overlay {
                stage(timing: timing, response: response, ripple_list: ripple_list)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
                    .ignoresSafeArea()
            }
        }
        .task(id: ready) { await prepare() }
        .task(id: preparing) {
            guard preparing else { return }

            #if targetEnvironment(simulator)
            // A gallery test that requires the Metal frame has its own launch deadline.
            if ProcessInfo.processInfo.environment["AGENT_TEST_WELCOME_RENDERER"] == "metal" { return }
            #endif

            // A slow renderer can still draw the final frame. Never start the greeting late.
            try? await Task.sleep(for: .seconds(2))
            if !Task.isCancelled && preparing { use_fallback() }
        }
        // The lookup may finish while Metal is presenting the first frame.
        .onChange(of: playback == nil ? .checking : destination) { _, result in
            playback?.resolve(result, at: CACurrentMediaTime())
        }
        .task(id: playback?.deadline) {
            guard let deadline = playback?.deadline else { return }
            let remaining = max(0, deadline - CACurrentMediaTime())
            try? await Task.sleep(for: .seconds(remaining))
            if !Task.isCancelled { finish_greeting() }
        }
        // Clearing playback before the parent updates greeted can redraw the opening pearl.
        .onChange(of: greeted) {
            if greeted { playback = nil }
        }
        .task(id: touch?.release) {
            guard touch?.release != nil else { return }
            try? await Task.sleep(for: .seconds(1.16))
            if !Task.isCancelled { touch = nil }
        }
        .task(id: touch?.tap) {
            if touch?.tap != nil { await chime?.play() }
        }
        .onChange(of: touching) {
            if !touching, touch?.release == nil { touch = nil }
        }
        .onChange(of: motion_enabled) { if !motion_enabled { stop() } }
        .onChange(of: scene_phase) { if scene_phase == .background { stop() } }
        .onDisappear { stop() }
    }

    private var allows_motion: Bool {
        !reduce_motion && !voice_over
    }

    private var motion_enabled: Bool {
        allows_motion && !covered
    }

    private var greeting: Bool {
        !greeted && motion_enabled
    }

    private var preparing: Bool {
        greeting && playback == nil
    }

    private func timing(at now: TimeInterval) -> WelcomeTiming {
        guard greeting else { return WelcomeTiming(seconds: WelcomeTiming.duration) }
        return playback?.timing(at: now) ?? WelcomeTiming(seconds: -WelcomeOrbit.approach)
    }

    private var ready: Bool {
        // Opening Join stops motion but keeps the same icon behind the sheet.
        allows_motion && layout.measured
    }

    private var create: ActionButton {
        ActionButton("Create workspace", prominent: true, working: pending == .create) { select(.create) }
    }

    private var join: ActionButton {
        ActionButton("Join workspace", working: pending == .join) { select(.join) }
    }

    private func stage(
        timing: WelcomeTiming,
        response: WelcomeResponse?,
        ripple_list: [WelcomeRipple]
    ) -> some View {
        ZStack {
            Color.clear
            // Keep the surface mounted while the timeline is paused between gestures.
            if let renderer, layout.measured {
                let local = layout.local
                let scale = min(display_scale, 2, 2560 / max(local.bounds.width, local.bounds.height))
                let scene = WelcomeScene(
                    layout: local,
                    timing: timing,
                    response: response,
                    light_mode: color_scheme == .light,
                    display_scale: scale
                )
                WelcomeSurface(
                    renderer: renderer,
                    scene: scene,
                    ripple_list: ripple_list,
                    on_first_frame: preparing ? begin_greeting : nil,
                    on_failure: use_fallback
                )

                let showing_labels = timing.show_choices && timing.label > 0 && playback != nil
                if showing_labels && pending == nil {
                    caption(create, frame: local.create, timing: timing)
                    caption(join, frame: local.join, timing: timing)
                }
            }
        }
        .onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: { layout.bounds = $0 }
    }

    private func caption(_ button: ActionButton, frame: CGRect, timing: WelcomeTiming) -> some View {
        let primary = button.prominent
        let ink = primary == (color_scheme == .dark) ? Color.black : Color.white
        let opacity = WelcomeTiming.smooth(Float(timing.label), from: 0.01, to: 0.66)
        // Keep the ink solid as the glass button replaces the pearl underneath it.
        let finish = WelcomeTiming.smooth(timing.finish(primary: primary), from: 0.85, to: 1)

        return button.button_title
            .foregroundStyle(ink)
            .blur(radius: 2.25 * (1 - timing.label))
            .offset(y: 18 * (1 - timing.label))
            .frame(width: frame.width, height: frame.height)
            .mask { Capsule().frame(width: timing.width(of: frame, primary: primary)) }
            .opacity(Double(opacity * (1 - finish)))
            .position(x: frame.midX, y: frame.midY)
    }

    @ViewBuilder private var interaction: some View {
        if motion_enabled && (greeting || renderer != nil) {
            Color.clear
                .contentShape(Rectangle())
                .gesture(
                    DragGesture(minimumDistance: 0, coordinateSpace: .global)
                        .updating($touching) { _, active, _ in active = true }
                        .onChanged { value in
                            if touch == nil { touch = WelcomeTouch() }
                            touch?.move(to: value.location, at: CACurrentMediaTime(), icon: layout.icon)
                        }
                        .onEnded { value in
                            touch?.end(at: value.location, time: CACurrentMediaTime(), icon: layout.icon)
                        },
                    isEnabled: !greeting
                )
                .accessibilityHidden(true)
                #if os(macOS)
                .focusable(greeting)
                .focusEffectDisabled()
                .focused($greeting_focused)
                .onChange(of: greeting, initial: true) { greeting_focused = greeting }
                .onExitCommand(perform: greeting ? finish_greeting : nil)
                // Keep the title bar available for dragging the window.
                .padding(.top, 32)
                #endif
        }
    }

    private func prepare() async {
        guard ready else {
            if !motion_enabled { stop() }
            return
        }

        if renderer == nil {
            let prepared = await WelcomeRenderer.load()
            guard !Task.isCancelled else { return }
            guard let prepared else { return use_fallback() }
            renderer = prepared
        }

        if chime == nil {
            chime = await Task.detached(priority: .utility) { WelcomeChime() }.value
        }
    }

    // A cold Metal surface may take several frames to appear. Hold the pearls
    // outside the viewport until the first frame has actually been presented.
    private func begin_greeting() {
        guard preparing else { return }
        playback = WelcomePlayback(started: CACurrentMediaTime(), destination: destination)
    }

    private func finish_greeting() {
        greeted = true
        renderer?.release_lights()
    }

    private func use_fallback() {
        renderer = nil
        stop()
    }

    private func stop() {
        finish_greeting()
        touch = nil
    }
}
