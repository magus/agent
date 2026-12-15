import SwiftUI

struct WelcomePreview: View {
    let show_tools: () -> Void
    let finished: () -> Void

    var body: some View {
        // Keep the real buttons interactive without starting either workspace flow.
        Welcome(
            create_workspace: show_tools,
            join_workspace: show_tools,
            availability: .available,
            retry: show_tools
        )
        .onAppear(perform: finished)
    }
}
