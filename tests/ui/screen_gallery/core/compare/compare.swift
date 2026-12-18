import AppKit

let arguments = CommandLine.arguments
let platform = arguments[1]
let screen = arguments[2]
let state = arguments[3]
let name = "\(screen)/\(state)/\(platform).png"
let root = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
let output_path = ProcessInfo.processInfo.environment["AGENT_GALLERY_DIR"] ?? "target/screen-gallery"
let output = URL(fileURLWithPath: output_path, relativeTo: root)
let references = root.appendingPathComponent("tests/ui/screen_gallery/screens")
let current = output.appendingPathComponent(name)
let reference_name = arguments.count == 5 ? "\(screen)/\(state)/\(platform).\(arguments[4]).png" : name
let reference = references.appendingPathComponent(reference_name)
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

func compare(_ reference: URL, with new: Pixels) throws -> Bool {
    guard files.fileExists(atPath: reference.path) else {
        print("New " + name)
        return false
    }
    var key_bounds = CGRect.null
    let creating = screen == "agent/secret_key" && state != "created"
    let replacing = screen == "agent/workspace_settings" && state.hasPrefix("key_")
    if creating || replacing {
        // Each run generates a fresh key. Compare the field and its copy button around the text.
        let file = current.deletingPathExtension().appendingPathExtension("key.json")
        let bounds = try JSONDecoder().decode([CGFloat].self, from: Data(contentsOf: file))
        guard bounds.count == 4, bounds[2] > 0, bounds[2] < 750,
              bounds[3] > 0, bounds[3] < 110 else { throw CocoaError(.fileReadCorruptFile) }
        key_bounds = CGRect(x: bounds[0], y: bounds[1], width: bounds[2], height: bounds[3]).integral
    }
    let old = try pixels(reference)
    if old == new { return true }
    // SpringBoard independently shows or hides the swipe bar on the iPhone 17e.
    let ignore_home_indicator = platform == "iphone" && old.width == 1170 && old.height == 2532
        && new.width == old.width && new.height == old.height
    let width = max(old.width, new.width)
    let height = max(old.height, new.height)
    let diff = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: width, pixelsHigh: height,
                                bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
                                bytesPerRow: width * 4, bitsPerPixel: 32)!
    let dest = diff.bitmapData!
    // Adjacent changed tiles share a marker. Keep its bounds tight to the changed pixels.
    let tile_size = 32
    let tile_columns = (width + tile_size - 1) / tile_size
    let tile_rows = (height + tile_size - 1) / tile_size
    var tile_bounds = Array(repeating: CGRect.null, count: tile_columns * tile_rows)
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
            // Simulator popover shadows varied by up to three levels on unchanged runs.
            let tolerance = platform == "macos" ? (border ? 12 : 4) : 3
            let home_indicator = ignore_home_indicator && (2493..<2508).contains(y) && (377..<794).contains(x)
            let key_glyph = key_bounds.contains(CGPoint(x: x, y: y))
            let same = home_indicator || key_glyph || common && (0..<4).allSatisfy { channel in
                abs(Int(old.bytes[a + channel]) - Int(new.bytes[b + channel])) <= tolerance
            }
            if same {
                let gray = UInt8(150 + Int(new.bytes[b]) / 3)
                for channel in 0..<3 { dest[target + channel] = gray }
            } else {
                count += 1
                let tile = (y / tile_size) * tile_columns + x / tile_size
                tile_bounds[tile] = tile_bounds[tile].union(CGRect(x: x, y: y, width: 1, height: 1))
                dest[target] = 230
                dest[target + 1] = 0
                dest[target + 2] = 115
            }
            dest[target + 3] = 255
        }
    }
    if count == 0 { return true }
    try diff.representation(using: .png, properties: [:])!.write(to: difference, options: .atomic)
    var regions: [[Int]] = []
    for tile in tile_bounds.indices where !tile_bounds[tile].isNull {
        var pending = [tile]
        var bounds = tile_bounds[tile]
        tile_bounds[tile] = .null
        while let next = pending.popLast() {
            let column = next % tile_columns
            let row = next / tile_columns
            for r in max(0, row - 1)...min(tile_rows - 1, row + 1) {
                for c in max(0, column - 1)...min(tile_columns - 1, column + 1) {
                    let neighbor = r * tile_columns + c
                    guard !tile_bounds[neighbor].isNull else { continue }
                    bounds = bounds.union(tile_bounds[neighbor])
                    tile_bounds[neighbor] = .null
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
exit(try compare(reference, with: capture) ? 0 : 1)
