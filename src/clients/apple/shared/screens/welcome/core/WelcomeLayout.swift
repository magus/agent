import Foundation

struct WelcomeLayout {
    var bounds: CGRect = .zero
    var icon: CGRect = .zero
    var create: CGRect = .zero
    var join: CGRect = .zero

    var measured: Bool {
        !bounds.isEmpty && !icon.isEmpty && !create.isEmpty && !join.isEmpty
    }

    var scale: Float { Float(icon.width / 201.2) }

    var local: WelcomeLayout {
        func relative(_ rect: CGRect) -> CGRect {
            rect.offsetBy(dx: -bounds.minX, dy: -bounds.minY)
        }

        return WelcomeLayout(
            bounds: relative(bounds), icon: relative(icon), create: relative(create), join: relative(join)
        )
    }
}
