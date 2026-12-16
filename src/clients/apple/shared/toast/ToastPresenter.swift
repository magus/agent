import Foundation
import Observation

@MainActor
@Observable
final class ToastPresenter {
    private(set) var current: Message?

    func show(_ text: String, kind: Kind) {
        current = Message(text: text, kind: kind)
    }

    func dismiss() {
        current = nil
    }

    struct Message: Identifiable {
        let id = UUID()
        let text: String
        let kind: Kind
    }

    enum Kind: CaseIterable {
        case success
        case error
    }
}
