import MetalKit
import SwiftUI

#if os(macOS)
private typealias WelcomeRepresentable = NSViewRepresentable
#else
private typealias WelcomeRepresentable = UIViewRepresentable
#endif

/// SwiftUI advances the clock. Metal draws only the requested frame and never
/// runs a second display link after the greeting or the last ripple ends.
struct WelcomeSurface: WelcomeRepresentable {
    let renderer: WelcomeRenderer
    let scene: WelcomeScene
    let ripple_list: [WelcomeRipple]
    let on_first_frame: (() -> Void)?
    let on_failure: () -> Void

    #if os(macOS)
    func makeNSView(context: Context) -> MTKView { make_view(context: context) }
    func updateNSView(_ view: MTKView, context: Context) { update(view, context: context) }
    #else
    func makeUIView(context: Context) -> MTKView { make_view(context: context) }
    func updateUIView(_ view: MTKView, context: Context) { update(view, context: context) }
    #endif

    func makeCoordinator() -> Coordinator {
        Coordinator()
    }

    private func make_view(context: Context) -> MTKView {
        let view = MTKView(frame: .zero, device: renderer.device)
        view.isPaused = true
        view.autoResizeDrawable = false
        view.presentsWithTransaction = true
        view.colorPixelFormat = .bgra8Unorm
        view.delegate = context.coordinator
        #if os(macOS)
        view.layer?.isOpaque = false
        #else
        view.isOpaque = false
        view.backgroundColor = .clear
        #endif
        return view
    }

    private func update(_ view: MTKView, context: Context) {
        let size = scene.size * scene.pixels_per_point
        let pixels = CGSize(width: CGFloat(size.x.rounded()), height: CGFloat(size.y.rounded()))
        guard pixels.width > 0 && pixels.height > 0 else { return }

        if view.drawableSize != pixels { view.drawableSize = pixels }
        context.coordinator.frame = self
        view.draw()
    }

    final class Coordinator: NSObject, MTKViewDelegate {
        var frame: WelcomeSurface?

        func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}

        func draw(in view: MTKView) {
            guard let frame, let drawable = view.currentDrawable else { return }

            do {
                let commands = try frame.renderer.draw(
                    scene: frame.scene,
                    ripple_list: frame.ripple_list,
                    into: drawable.texture
                )
                if let begin = frame.on_first_frame {
                    #if targetEnvironment(simulator)
                    // The simulator has no drawable presentation callback.
                    commands.addCompletedHandler { _ in
                        DispatchQueue.main.async { begin() }
                    }
                    #else
                    drawable.addPresentedHandler { _ in
                        DispatchQueue.main.async { begin() }
                    }
                    #endif
                }
                commands.commit()
                // Present the tile and its SwiftUI title in the same transaction.
                commands.waitUntilScheduled()
                drawable.present()
            } catch {
                NSLog("Could not draw Welcome: %@", error.localizedDescription)
                DispatchQueue.main.async { frame.on_failure() }
            }
        }
    }
}

extension WelcomeRenderer {
    @MainActor
    static func load() async -> WelcomeRenderer? {
        #if targetEnvironment(simulator)
        if ProcessInfo.processInfo.environment["AGENT_TEST_WELCOME_RENDERER"] == "static" { return nil }
        #endif

        guard let device = MTLCreateSystemDefaultDevice(),
            let url = Bundle.main.url(forResource: "WelcomeShaders", withExtension: "metal")
        else { return nil }

        return await Task.detached(priority: .userInitiated) {
            do {
                let source = try String(contentsOf: url, encoding: .utf8)
                return try WelcomeRenderer(device: device, source: source)
            } catch {
                NSLog("Could not prepare Welcome: %@", error.localizedDescription)
                return nil
            }
        }.value
    }
}
