import SwiftUI

extension View {
    func error_toast(_ message: String?) -> some View {
        modifier(ErrorToast(message: message))
    }
}

private struct ErrorToast: ViewModifier {
    let message: String?
    @State private var dismissed = false

    func body(content: Content) -> some View {
        content
            .overlay(alignment: .top) {
                if let message, !dismissed {
                    HStack(alignment: .top, spacing: 10) {
                        Image(systemName: "exclamationmark.circle.fill")
                            .foregroundStyle(.red)
                            .accessibilityLabel("Error")

                        ViewThatFits(in: .vertical) {
                            error_text(message)
                            ScrollView { error_text(message) }
                        }
                        .frame(maxHeight: 160)
                        .fixedSize(horizontal: false, vertical: true)

                        Button {
                            dismissed = true
                        } label: {
                            Image(systemName: "xmark")
                                .padding(4)
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel("Dismiss error")
                    }
                    .padding(12)
                    .background(.red.opacity(0.12))
                    .background(.background)
                    .clipShape(RoundedRectangle(cornerRadius: 10))
                    .overlay {
                        RoundedRectangle(cornerRadius: 10)
                            .strokeBorder(.red.opacity(0.30))
                            .allowsHitTesting(false)
                    }
                    .shadow(color: .black.opacity(0.12), radius: 4, y: 2)
                    .frame(maxWidth: 560)
                    .padding(12)
                }
            }
            .onChange(of: message) { dismissed = false }
    }

    private func error_text(_ message: String) -> some View {
        Text(message)
            .font(.body)
            .textSelection(.enabled)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}
