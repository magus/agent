import SwiftUI

@MainActor
struct ToastHost<Content: View>: View {
    @ViewBuilder let content: Content

    @State private var toast = ToastPresenter()

    var body: some View {
        content
            .environment(toast)
            .background { ToastWindow(toast: toast) }
    }
}

struct ToastOverlay: View {
    let toast: ToastPresenter
    let hit_area: (CGRect) -> Void

    @Environment(\.accessibilityReduceMotion) private var reduce_motion

    var body: some View {
        GeometryReader { bounds in
            overlay(in: bounds)
        }
    }

    private func overlay(in bounds: GeometryProxy) -> some View {
        #if os(macOS)
        // Reserve the window controls' row above the toast.
        let top_inset: CGFloat = 32
        let row_height: CGFloat = 32
        #else
        let top_inset: CGFloat = 0
        let row_height: CGFloat = 44
        #endif

        return ZStack(alignment: .top) {
            if let message = toast.current {
                ToastView(message: message) {
                    guard toast.current?.id == message.id else { return }
                    toast.dismiss()
                }
                .onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: { frame in
                    // A replacement can appear before the previous toast finishes leaving.
                    guard toast.current?.id == message.id else { return }
                    hit_area(frame)
                }
                .id(message.id)
                .padding(.horizontal, ToastView.edge_inset(for: bounds.size.width))
                .frame(minHeight: row_height)
                .padding(.top, top_inset)
                .transition(reduce_motion ? .opacity : .move(edge: .top).combined(with: .opacity))
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .animation(.interaction, value: toast.current != nil)
    }
}
