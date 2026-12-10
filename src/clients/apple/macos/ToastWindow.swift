import AppKit
import SwiftUI

struct ToastWindow: NSViewRepresentable {
    let toast: ToastPresenter

    func makeNSView(context: Context) -> Anchor {
        Anchor(toast: toast)
    }

    func updateNSView(_ view: Anchor, context: Context) {
        view.set_visible(toast.current != nil)
    }

    private final class ToastPanel: NSPanel {
        override var canBecomeKey: Bool { false }
        override var canBecomeMain: Bool { false }
    }

    @MainActor final class Anchor: NSView {
        private let toast: ToastPresenter
        private var panel: ToastPanel?
        private var hide: Task<Void, Never>?

        init(toast: ToastPresenter) {
            self.toast = toast
            super.init(frame: .zero)
        }

        private func make_panel() -> ToastPanel {
            let panel = ToastPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: true)
            panel.backgroundColor = .clear
            panel.isOpaque = false
            panel.hasShadow = false
            panel.hidesOnDeactivate = true
            panel.worksWhenModal = true
            panel.isReleasedWhenClosed = false
            panel.level = .floating
            panel.contentView = NSHostingView(rootView: ToastOverlay(toast: toast, hit_area: { _ in }))
            return panel
        }

        required init?(coder: NSCoder) { nil }

        override func viewWillMove(toWindow newWindow: NSWindow?) {
            if let window { NotificationCenter.default.removeObserver(self, name: NSWindow.didResizeNotification, object: window) }
            if let panel {
                panel.parent?.removeChildWindow(panel)
                panel.orderOut(nil)
            }
            super.viewWillMove(toWindow: newWindow)
            if let newWindow {
                NotificationCenter.default.addObserver(self, selector: #selector(sync_panel_frame), name: NSWindow.didResizeNotification, object: newWindow)
            }
        }

        @objc private func sync_panel_frame() {
            if let window { panel?.setFrame(window.frame, display: true) }
        }

        func set_visible(_ visible: Bool) {
            hide?.cancel()
            if visible, let window {
                let panel = panel ?? make_panel()
                self.panel = panel
                sync_panel_frame()
                if panel.parent == nil { window.addChildWindow(panel, ordered: .above) }
                panel.orderFront(nil)
            } else if let panel, panel.isVisible {
                hide = Task {
                    try? await Task.sleep(for: .milliseconds(400))
                    guard !Task.isCancelled else { return }
                    panel.parent?.removeChildWindow(panel)
                    panel.orderOut(nil)
                }
            }
        }
    }
}
