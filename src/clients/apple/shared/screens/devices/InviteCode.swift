import CoreImage.CIFilterBuiltins
import SwiftUI

enum InviteCode: View {
    case loading
    case ready(CGImage)

    var body: some View {
        content
            .padding(20)
            .background(.white, in: RoundedRectangle(cornerRadius: 16))
            .frame(width: 205, height: 205)
            .frame(maxWidth: .infinity)
    }

    nonisolated static func render(_ url: URL) async -> CGImage? {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(url.absoluteString.utf8)
        filter.correctionLevel = "M"

        guard let output = filter.outputImage else { return nil }
        return context.createCGImage(output, from: output.extent)
    }

    @ViewBuilder private var content: some View {
        switch self {
        case .loading:
            LoadingSkeleton(label: "Creating invite") {
                InviteCodeSkeleton()
                    .fill(.black.opacity(0.23), style: FillStyle(eoFill: true))
            }
        case let .ready(image):
            Image(decorative: image, scale: 1)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
                .accessibilityElement()
                .accessibilityLabel("Invite QR code")
        }
    }

    nonisolated private static let context = CIContext()
}
