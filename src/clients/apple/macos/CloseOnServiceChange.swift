import SwiftUI

struct CloseOnServiceChange: ViewModifier {
    let model: ChatModel
    @Environment(\.dismissWindow) private var dismiss_window

    func body(content: Content) -> some View {
        content.onChange(of: model.connection_revision) {
            dismiss_window()
        }
    }
}
