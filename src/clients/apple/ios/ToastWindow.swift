import SwiftUI
import UIKit

struct ToastWindow: UIViewRepresentable {
    let toast: ToastPresenter

    func makeUIView(context: Context) -> Anchor {
        Anchor(toast: toast)
    }

    func updateUIView(_ view: Anchor, context: Context) {
        view.set_visible(toast.current != nil)
    }

    final class Anchor: UIView {
        private let toast: ToastPresenter
        private var overlay: OverlayWindow?
        private var hide: Task<Void, Never>?

        init(toast: ToastPresenter) {
            self.toast = toast
            super.init(frame: .zero)
        }

        required init?(coder: NSCoder) { nil }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            overlay?.isHidden = true
            overlay = nil
            guard let scene = window?.windowScene else { return }

            let panel = OverlayWindow(windowScene: scene)
            let content = ToastOverlay(toast: toast) { [weak panel] rect in
                panel?.hit_area = rect
            }
            let host = UIHostingController(rootView: content)
            host.view.backgroundColor = .clear
            panel.backgroundColor = .clear
            panel.rootViewController = host
            panel.windowLevel = .normal + 1
            panel.isHidden = toast.current == nil
            overlay = panel
        }

        func set_visible(_ visible: Bool) {
            hide?.cancel()
            if visible {
                overlay?.isHidden = false
            } else if overlay?.isHidden == false {
                // Stop catching taps as soon as the toast starts to leave.
                overlay?.hit_area = .null

                hide = Task {
                    try? await Task.sleep(for: .milliseconds(400))
                    guard !Task.isCancelled else { return }
                    overlay?.isHidden = true
                }
            }
        }
    }

    private final class OverlayWindow: UIWindow {
        var hit_area = CGRect.null
        override var canBecomeKey: Bool { false }

        override func point(inside point: CGPoint, with event: UIEvent?) -> Bool {
            hit_area.contains(point)
        }
    }
}
