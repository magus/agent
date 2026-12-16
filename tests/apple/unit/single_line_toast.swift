import SwiftUI

@main
@MainActor
struct SingleLineToast {
    static func main() {
        for width: CGFloat in [264, 432, 520, 1000] {
            let inset = ToastView.edge_inset(for: width)
            let available = width - 2 * inset
            precondition(available == min(width - 32, 400), "Unexpected Mac toast width at \(width)")
        }

        let message = ToastPresenter.Message(text: "Failed to create workspace", kind: .error)
        let toast = ToastView(message: message, dismiss: {})
        let renderer = ImageRenderer(content: toast)

        guard let full = renderer.cgImage else {
            fatalError("Could not render the toast at its natural width")
        }

        let available_width = 160
        renderer.proposedSize = ProposedViewSize(width: CGFloat(available_width), height: nil)
        guard let narrow = renderer.cgImage else {
            fatalError("Could not render the narrow toast")
        }

        precondition(full.width > available_width, "The fixture must need more than the available width")
        precondition(narrow.width <= available_width, "The toast overflowed its available width")
        precondition(narrow.height <= full.height, "The toast wrapped onto another line")
    }
}
