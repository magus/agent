import CoreGraphics

struct DebugDock {
    private let bounds: CGRect

    init(size: CGSize) {
        // A 44 pt target with 8 pt of clearance around the safe area.
        let inset: CGFloat = 30
        bounds = CGRect(
            x: min(inset, size.width / 2),
            y: min(inset, size.height / 2),
            width: max(0, size.width - 2 * inset),
            height: max(0, size.height - 2 * inset)
        )
    }

    func position(x: Double, y: Double) -> CGPoint {
        CGPoint(x: bounds.minX + x * bounds.width, y: bounds.minY + y * bounds.height)
    }

    func move(from origin: CGPoint, by translation: CGSize) -> CGPoint {
        CGPoint(
            x: min(bounds.maxX, max(bounds.minX, origin.x + translation.width)),
            y: min(bounds.maxY, max(bounds.minY, origin.y + translation.height))
        )
    }

    // Store fractions so the same edge survives rotation and window resizing.
    func nearest_edge(to point: CGPoint) -> CGPoint {
        let horizontal = min(point.x - bounds.minX, bounds.maxX - point.x)
        let vertical = min(point.y - bounds.minY, bounds.maxY - point.y)

        if horizontal < vertical {
            return CGPoint(
                x: point.x < bounds.midX ? 0 : 1,
                y: (point.y - bounds.minY) / max(1, bounds.height)
            )
        }

        return CGPoint(
            x: (point.x - bounds.minX) / max(1, bounds.width),
            y: point.y < bounds.midY ? 0 : 1
        )
    }
}
