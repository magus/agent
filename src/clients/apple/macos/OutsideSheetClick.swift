import AppKit
import SwiftUI

// AppKit blocks clicks in a sheet's parent before SwiftUI can handle them.
struct OutsideSheetClick: NSViewRepresentable {
    let dismiss: () -> Void

    func makeNSView(context: Context) -> Anchor {
        Anchor()
    }

    func updateNSView(_ view: Anchor, context: Context) {
        view.dismiss = dismiss
    }

    final class Anchor: NSView {
        var dismiss: (() -> Void)?
        private var monitor: Any?

        override func viewWillMove(toWindow window: NSWindow?) {
            super.viewWillMove(toWindow: window)
            if let monitor {
                NSEvent.removeMonitor(monitor)
                self.monitor = nil
            }
            guard let window else { return }

            monitor = NSEvent.addLocalMonitorForEvents(matching: .leftMouseDown) { [weak self, weak window] event in
                guard let parent = window?.sheetParent, event.window === parent else { return event }
                self?.dismiss?()
                return nil
            }
        }
    }
}
