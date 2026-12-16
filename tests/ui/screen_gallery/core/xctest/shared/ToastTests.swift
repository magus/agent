import ImageIO
import SwiftUI
import UniformTypeIdentifiers
import XCTest

@MainActor
final class ToastTests: XCTestCase {
    func test_toast() throws {
        try save("styles") {
            ForEach(ToastPresenter.Kind.allCases, id: \.self) { kind in
                self.toast(String(describing: kind), kind: kind)
            }
        }

        try save("widths") {
            let text = "Lorem ipsum dolor sit amet, sed do"
            let overflow = "\(text) eiusmod tempor incididunt ut labore et dolore magna aliqua."

            sample("Full size", text: text, width: width)
            sample("Scaled to fit", text: text, width: narrow_width)
            sample("Truncated", text: overflow, width: width)
        }
    }

    #if os(macOS)
    private let width: CGFloat = 1000
    private let narrow_width: CGFloat = 264
    #else
    private let width: CGFloat = 390
    private let narrow_width: CGFloat = 320
    #endif

    private func sample(
        _ title: String,
        text: String,
        width: CGFloat
    ) -> some View {
        VStack(spacing: 10) {
            Text("\(title) · \(Int(width)) pt")
                .font(.caption.monospacedDigit())
                .foregroundStyle(.secondary)
            toast(text, kind: .error)
                .padding(.horizontal, ToastView.edge_inset(for: width))
        }
        .frame(width: width)
    }

    private func toast(
        _ text: String,
        kind: ToastPresenter.Kind
    ) -> some View {
        let message = ToastPresenter.Message(text: text, kind: kind)
        return ToastView(message: message, dismiss: {})
    }

    private func save(
        _ state: String,
        @ViewBuilder content: () -> some View
    ) throws {
        #if os(macOS)
        let scale: CGFloat = 2
        let filename = "macos.png"
        #else
        let scale: CGFloat = 3
        let filename = "iphone.png"
        #endif

        let preview = VStack(spacing: 24, content: content)
            .padding(.vertical, 24)
            .frame(width: width)
            .background(Color(white: 0.11))
            .environment(\.colorScheme, .dark)

        let renderer = ImageRenderer(content: preview)
        renderer.scale = scale
        let image = try XCTUnwrap(renderer.cgImage)

        let folder = URL.documentsDirectory.appending(path: "gallery/agent/toast/\(state)")
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)

        let path = folder.appending(path: filename)
        let png = UTType.png.identifier as CFString
        let output = try XCTUnwrap(CGImageDestinationCreateWithURL(path as CFURL, png, 1, nil))
        CGImageDestinationAddImage(output, image, nil)
        XCTAssertTrue(CGImageDestinationFinalize(output))
    }
}
