import AppKit

// XCTest includes the desktop at transparent pixels. Compare both original
// screenshots for stability before recovering the window's transparency.
struct WindowFrame: Equatable {
    let black: Data
    let white: Data

    func image() throws -> NSBitmapImageRep {
        let dark = try bitmap(black)
        let light = try bitmap(white)
        guard dark.width == light.width, dark.height == light.height,
              dark.bytesPerRow == light.bytesPerRow,
              let dark_data = dark.data, let light_data = light.data else {
            throw CocoaError(.fileReadCorruptFile)
        }

        let byte_count = dark.bytesPerRow * dark.height
        withExtendedLifetime(light) {
            restore_alpha(in: dark_data, using: light_data, byte_count: byte_count)
        }

        guard let window = dark.makeImage() else { throw CocoaError(.fileReadCorruptFile) }
        return NSBitmapImageRep(cgImage: window)
    }

    private func restore_alpha(
        in dark: UnsafeMutableRawPointer,
        using light: UnsafeRawPointer,
        byte_count: Int
    ) {
        // Over black, RGB already contains the window color multiplied by alpha.
        // White adds 255 × (1 − alpha) to each channel. Average the three readings
        // to account for rounding. Opaque pixels need no changes.
        let base = dark.assumingMemoryBound(to: UInt8.self)
        let bright = light.assumingMemoryBound(to: UInt8.self)
        var i = 0
        while i < byte_count {
            if memcmp(base + i, bright + i, 4) != 0 {
                let red = Int(bright[i]) - Int(base[i])
                let green = Int(bright[i + 1]) - Int(base[i + 1])
                let blue = Int(bright[i + 2]) - Int(base[i + 2])
                let background = (red + green + blue + 1) / 3
                base[i + 3] = UInt8(clamping: 255 - background)
            }
            i += 4
        }
    }

    private func bitmap(_ png: Data) throws -> CGContext {
        guard let image = NSBitmapImageRep(data: png)?.cgImage,
              let space = CGColorSpace(name: CGColorSpace.displayP3) else {
            throw CocoaError(.fileReadCorruptFile)
        }

        guard let bitmap = CGContext(
            data: nil,
            width: image.width,
            height: image.height,
            bitsPerComponent: 8,
            bytesPerRow: 4 * image.width,
            space: space,
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
        ) else { throw CocoaError(.fileReadCorruptFile) }

        bitmap.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        return bitmap
    }
}
