import SwiftUI

struct AddWorkspace: View {
    let create: () -> Void
    let join: () -> Void
    let back: () -> Void
    #if os(iOS)
    @State private var height: CGFloat = 248
    #endif

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 12) {
                SheetBackButton(action: back)
                Text("Add workspace")
                    .font(.title2.weight(.semibold))
                    .accessibilityAddTraits(.isHeader)
            }
            .padding(.bottom, 8)

            ActionButton("Create workspace", prominent: true, action: create)
            ActionButton("Join workspace", action: join)
        }
        .padding(24)
        #if os(iOS)
        .fixedSize(horizontal: false, vertical: true)
        .onGeometryChange(for: CGFloat.self) { $0.size.height } action: { height = $0 }
        .presentationDetents([.height(height)])
        #else
        .frame(width: 420)
        .onExitCommand(perform: back)
        .background { OutsideSheetClick(dismiss: back) }
        #endif
    }
}
