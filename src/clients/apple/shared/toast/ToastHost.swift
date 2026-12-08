import SwiftUI

@MainActor
struct ToastHost<Content: View>: View {
    @ViewBuilder let content: Content

    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @State private var toast = ToastPresenter()

    var body: some View {
        content
            .environment(toast)
            .overlay {
                GeometryReader { bounds in
                    overlay(in: bounds)
                        .ignoresSafeArea(.container, edges: .top)
                }
            }
    }

    private func overlay(in bounds: GeometryProxy) -> some View {
        #if os(macOS)
        // Reserve the window controls' row above the toast.
        let top_inset: CGFloat = 32
        let row_height: CGFloat = 32
        #else
        let top_inset = bounds.safeAreaInsets.top
        let row_height: CGFloat = 44
        #endif

        return ZStack(alignment: .top) {
            if let message = toast.current {
                ToastView(message: message) {
                    guard toast.current?.id == message.id else { return }
                    toast.dismiss()
                }
                .id(message.id)
                #if os(iOS)
                .padding(.horizontal, 64)
                #endif
                .frame(minHeight: row_height)
                .padding(.top, top_inset)
                .transition(reduce_motion ? .opacity : .move(edge: .top).combined(with: .opacity))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .animation(.interaction, value: toast.current != nil)
    }
}
