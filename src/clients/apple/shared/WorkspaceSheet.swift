import SwiftUI

struct WorkspaceSheet<Content: View>: View {
    var saving = false
    let cancel: () -> Void
    var dismiss_keyboard: (() -> Void)?
    @ViewBuilder let content: () -> Content

    @Environment(\.colorScheme) private var color_scheme
    #if os(iOS)
    @State private var height: CGFloat = 260
    #endif

    var body: some View {
        Group {
            #if os(iOS)
            ScrollView {
                form
                    .padding(.top, 8)
                    .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { height = $0 }
            }
            .scrollBounceBehavior(.basedOnSize)
            .presentationDetents([.height(height)])
            .presentationDragIndicator(.visible)
            #else
            form
                .frame(width: 420)
                .fixedSize(horizontal: false, vertical: true)
                .onExitCommand(perform: cancel)
                .background { OutsideSheetClick(dismiss: cancel) }
            #endif
        }
        .presentationBackground(color_scheme == .dark ? Color.black : Color.white)
        .interactiveDismissDisabled(saving)
    }

    private var form: some View {
        VStack(alignment: .leading, spacing: 20, content: content)
            .padding(24)
            #if os(iOS)
            .background {
                if let dismiss_keyboard {
                    Color.clear
                        .contentShape(.rect)
                        .onTapGesture(perform: dismiss_keyboard)
                        .accessibilityHidden(true)
                }
            }
            #endif
    }
}
