import AppKit

@main
struct WindowFrameTest {
    static func main() throws {
        // An opaque pixel, translucent red, a black shadow and a clear pixel.
        let green = NSColor(displayP3Red: 0, green: 1, blue: 0, alpha: 1)
        let dark_red = NSColor(displayP3Red: 128 / 255, green: 0, blue: 0, alpha: 1)
        let light_red = NSColor(displayP3Red: 1, green: 127 / 255, blue: 127 / 255, alpha: 1)
        let gray = NSColor(white: 64 / 255, alpha: 1)
        let black = row([green, dark_red, .black, .black])
        let white = row([green, light_red, gray, .white])
        let frame = WindowFrame(black: black, white: white)
        let image = try frame.image()

        let color_list = (0..<4).map { image.colorAt(x: $0, y: 0)! }
        let alpha_list = color_list.map { Int(($0.alphaComponent * 255).rounded()) }
        precondition(alpha_list == [255, 128, 191, 0])
        precondition(color_list[0].greenComponent == 1)
        precondition(color_list[1].redComponent == 1)
        precondition(color_list[1].greenComponent == 0)
        precondition(color_list[2].redComponent == 0)

        let resized = WindowFrame(black: black, white: row([.white]))
        do {
            _ = try resized.image()
            fatalError("Accepted a window that changed size between captures")
        } catch CocoaError.fileReadCorruptFile {
            return
        }
    }

    private static func row(_ color_list: [NSColor]) -> Data {
        let bitmap = CGContext(
            data: nil,
            width: color_list.count,
            height: 1,
            bitsPerComponent: 8,
            bytesPerRow: 4 * color_list.count,
            space: CGColorSpace(name: CGColorSpace.displayP3)!,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        )!
        for (x, color) in color_list.enumerated() {
            bitmap.setFillColor(color.cgColor)
            bitmap.fill(CGRect(x: x, y: 0, width: 1, height: 1))
        }
        let image = NSBitmapImageRep(cgImage: bitmap.makeImage()!)
        return image.representation(using: .png, properties: [:])!
    }
}
