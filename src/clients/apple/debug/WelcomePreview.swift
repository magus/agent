import SwiftUI

struct WelcomePreview: View {
    let show_tools: () -> Void
    let finished: () -> Void

    @State private var greeted = false

    var body: some View {
        // Keep the real buttons interactive without starting either workspace flow.
        Welcome(
            select: { _ in show_tools() },
            pending: nil,
            destination: .choices,
            covered: false,
            greeted: $greeted
        )
        .onChange(of: greeted) {
            if greeted { finished() }
        }
    }
}
