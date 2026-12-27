import SwiftUI

// A list opened from Workspace, with its title and a button that adds to it.
struct WorkspacePage<Content: View>: View {
    let title: LocalizedStringKey
    let add_label: LocalizedStringKey
    let can_add: Bool
    let add: () -> Void
    let back: () -> Void
    @ViewBuilder let content: () -> Content

    #if os(iOS)
    @Environment(ToastPresenter.self) private var toast
    #endif

    #if os(macOS)
    var body: some View {
        content()
            .safeAreaInset(edge: .top, spacing: 0) {
                HStack {
                    Text(title)
                        .font(.largeTitle.weight(.semibold))
                        .accessibilityAddTraits(.isHeader)
                    Spacer()
                    add_button.buttonStyle(.plain)
                }
                .frame(maxWidth: 540)
                .padding(.horizontal, 24)
                .padding(.top, 24)
                .padding(.bottom, 12)
            }
            .overlay(alignment: .topLeading) {
                MacBackButton(action: back)
                    .padding(.leading, 80)
                    .padding(.top, 2)
                    .frame(maxHeight: .infinity, alignment: .top)
                    .ignoresSafeArea(.container, edges: .top)
            }
            .background { AppBackground() }
    }
    #else
    var body: some View {
        content()
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .principal) {
                    Text(title)
                        .font(.headline)
                        .accessibilityAddTraits(.isHeader)
                        .opacity(toast.current == nil ? 1 : 0)
                        .accessibilityHidden(toast.current != nil)
                        .animation(.interaction, value: toast.current == nil)
                }
                ToolbarItem(placement: .topBarTrailing) { add_button }
            }
            .background { AppBackground() }
    }
    #endif

    private var add_button: some View {
        Button(action: add) {
            #if os(macOS)
            ListIcon("plus")
            #else
            Image(systemName: "plus")
            #endif
        }
        .accessibilityLabel(add_label)
        .help(add_label)
        .disabled(!can_add)
    }
}
