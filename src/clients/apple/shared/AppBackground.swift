import SwiftUI

struct AppBackground: View {
    @Environment(\.colorScheme) private var color_scheme

    var body: some View {
        let white: Double = color_scheme == .dark ? 0 : 1
        Color(.sRGB, white: white, opacity: 1)
            .ignoresSafeArea()
            #if os(macOS)
            .gesture(WindowDragGesture())
            #endif
    }
}
