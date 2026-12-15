import CoreGraphics

@main
struct DebugDockTests {
    static func main() {
        let portrait = DebugDock(size: CGSize(width: 390, height: 844))
        let landscape = DebugDock(size: CGSize(width: 844, height: 390))

        for edge in [
            CGPoint(x: 0, y: 0.5),
            CGPoint(x: 1, y: 0.5),
            CGPoint(x: 0.5, y: 0),
            CGPoint(x: 0.5, y: 1),
        ] {
            let center = portrait.position(x: 0.5, y: 0.5)
            let offset = CGSize(width: (edge.x - 0.5) * 300, height: (edge.y - 0.5) * 700)
            let release = portrait.move(from: center, by: offset)
            let saved = portrait.nearest_edge(to: release)
            precondition(saved == edge)

            let rotated = landscape.position(x: saved.x, y: saved.y)
            precondition(landscape.nearest_edge(to: rotated) == edge)
        }

        let origin = portrait.position(x: 1, y: 0.62)
        let clamped = portrait.move(from: origin, by: CGSize(width: -700, height: 900))
        precondition(clamped == CGPoint(x: 30, y: 814))

        let collapsed = DebugDock(size: .zero)
        precondition(collapsed.nearest_edge(to: .zero).x.isFinite)
    }
}
