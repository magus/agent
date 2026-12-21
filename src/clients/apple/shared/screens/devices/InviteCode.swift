import CoreImage.CIFilterBuiltins
import SwiftUI

struct InviteCode: View {
    let url: URL

    var body: some View {
        if let code = image {
            Image(decorative: code, scale: 1)
                .interpolation(.none)
                .resizable()
                .scaledToFit()
                .padding(20)
                .background(.white, in: RoundedRectangle(cornerRadius: 16))
                .accessibilityElement()
                .accessibilityLabel("Invite QR code")
        }
    }

    private var image: CGImage? {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(url.absoluteString.utf8)
        filter.correctionLevel = "M"
        guard let output = filter.outputImage else { return nil }
        return Self.context.createCGImage(output, from: output.extent)
    }

    private static let context = CIContext()
}
