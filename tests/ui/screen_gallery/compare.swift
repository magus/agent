import AppKit

let arguments = CommandLine.arguments
let platform = arguments[1]
let screen = arguments[2]
let state = arguments[3]
let name = "\(platform)/\(screen)/\(state).png"
let root = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
let output = root.appendingPathComponent("target/screen-gallery")
let references = root.appendingPathComponent("tests/ui/screen_gallery/references")
let current = output.appendingPathComponent(name)
let reference = references.appendingPathComponent(name)
let difference = current.deletingPathExtension().appendingPathExtension("diff.png")
let metadata = difference.deletingPathExtension().appendingPathExtension("json")
let files = FileManager.default

func pixels(_ url: URL) throws -> (width: Int, height: Int, bytes: [UInt8]) {
    let data = try Data(contentsOf: url)
    guard let image = NSBitmapImageRep(data: data)?.cgImage else {
        throw CocoaError(.fileReadCorruptFile)
    }
    let width = image.width
    let height = image.height
    var bytes = [UInt8](repeating: 0, count: width * height * 4)
    try bytes.withUnsafeMutableBytes { storage in
        guard let context = CGContext(data: storage.baseAddress, width: width, height: height,
                                      bitsPerComponent: 8, bytesPerRow: width * 4,
                                      space: CGColorSpace(name: CGColorSpace.sRGB)!,
                                      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
    }
    return (width, height, bytes)
}

typealias Pixels = (width: Int, height: Int, bytes: [UInt8])

func compare(_ reference: URL, with new: Pixels, reportDifference: Bool) throws -> Bool {
    guard files.fileExists(atPath: reference.path) else {
        print("Missing reference: " + name)
        return false
    }
    let old = try pixels(reference)
    if old == new { return true }
    let width = max(old.width, new.width)
    let height = max(old.height, new.height)
    let diff = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height,
                                bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                                bytesPerRow: width * 4, bitsPerPixel: 32)!
    let dest = diff.bitmapData!
    // Adjacent changed tiles share a marker. Keep its bounds tight to the changed pixels.
    let tileSize = 32
    let tileColumns = (width + tileSize - 1) / tileSize
    let tileRows = (height + tileSize - 1) / tileSize
    var tileBounds = Array(repeating: CGRect.null, count: tileColumns * tileRows)
    var count = 0
    for y in 0..<height {
        for x in 0..<width {
            let target = (y * width + x) * 4
            let a = (y * old.width + x) * 4
            let b = (y * new.width + x) * 4
            let common = x < old.width && x < new.width && y < old.height && y < new.height
            // WindowServer can round the same translucent Mac surface differently between captures.
            // The outer two pixels include the antialiased window border.
            let border = min(x, y, width - 1 - x, height - 1 - y) < 2
            // The native empty-search sidebar uses vibrancy. The same label varied by
            // eleven sRGB levels across unchanged captures of the regular app.
            let searchSidebar = screen == "conversation" && state == "search" && x < width / 3
            // Simulator popover shadows varied by up to three levels on unchanged runs.
            let tolerance = platform == "macos" ? (border || searchSidebar ? 12 : 4) : 3
            let same = common && (0..<4).allSatisfy { channel in
                abs(Int(old.bytes[a + channel]) - Int(new.bytes[b + channel])) <= tolerance
            }
            if same {
                let gray = UInt8(150 + Int(new.bytes[b]) / 3)
                for channel in 0..<3 { dest[target + channel] = gray }
            } else {
                count += 1
                if reportDifference {
                    let tile = (y / tileSize) * tileColumns + x / tileSize
                    tileBounds[tile] = tileBounds[tile].union(CGRect(x: x, y: y, width: 1, height: 1))
                }
                dest[target] = 230
                dest[target + 1] = 0
                dest[target + 2] = 115
            }
            dest[target + 3] = 255
        }
    }
    if count == 0 { return true }
    if !reportDifference { return false }
    try diff.representation(using: .png, properties: [:])!.write(to: difference, options: .atomic)
    var regions: [[Int]] = []
    for tile in tileBounds.indices where !tileBounds[tile].isNull {
        var pending = [tile]
        var bounds = tileBounds[tile]
        tileBounds[tile] = .null
        while let next = pending.popLast() {
            let column = next % tileColumns
            let row = next / tileColumns
            for r in max(0, row - 1)...min(tileRows - 1, row + 1) {
                for c in max(0, column - 1)...min(tileColumns - 1, column + 1) {
                    let neighbor = r * tileColumns + c
                    guard !tileBounds[neighbor].isNull else { continue }
                    bounds = bounds.union(tileBounds[neighbor])
                    tileBounds[neighbor] = .null
                    pending.append(neighbor)
                }
            }
        }
        regions.append([Int(bounds.minX), Int(bounds.minY), Int(bounds.width), Int(bounds.height)])
    }
    struct Summary: Encodable {
        let count, total: Int
        let regions: [[Int]]
    }
    let summary = Summary(count: count, total: width * height, regions: regions)
    try JSONEncoder().encode(summary).write(to: metadata, options: .atomic)
    print("\(name): \(count) changed pixels")
    return false
}

for file in [difference, metadata] where files.fileExists(atPath: file.path) {
    try files.removeItem(at: file)
}
let capture = try pixels(current)
if platform == "macos" && screen == "workspace" && state == "save_key" {
    // A client-generated key can wrap across two or three lines.
    let threeLines = reference.deletingPathExtension().appendingPathComponent("three_lines.png")
    guard files.fileExists(atPath: reference.path), files.fileExists(atPath: threeLines.path) else {
        print("Missing reference for the two-line or three-line key: " + name)
        exit(1)
    }
    if try compare(threeLines, with: capture, reportDifference: false) { exit(0) }
}
exit(try compare(reference, with: capture, reportDifference: true) ? 0 : 1)
