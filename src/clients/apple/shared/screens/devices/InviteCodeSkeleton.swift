import SwiftUI

// The fixed pattern has no encoded data. Each O marks the start of a corner.
struct InviteCodeSkeleton: Shape {
    func path(in rect: CGRect) -> Path {
        // Leave half a square clear on each side of the 23-square grid.
        let unit = min(rect.width, rect.height) / 24
        var path = Path()

        for (row, line) in Self.pattern.enumerated() {
            for (column, symbol) in line.enumerated() where symbol != " " {
                let x = rect.minX + (CGFloat(column) + 0.5) * unit
                let y = rect.minY + (CGFloat(row) + 0.5) * unit

                func square(size: CGFloat, inset: CGFloat, radius: CGFloat) {
                    let box = CGRect(x: x, y: y, width: size * unit, height: size * unit)
                    let shape = box.insetBy(dx: inset * unit, dy: inset * unit)
                    let corner = CGSize(width: radius * unit, height: radius * unit)
                    path.addRoundedRect(in: shape, cornerSize: corner)
                }

                if symbol == "O" {
                    square(size: 5, inset: 0.06, radius: 0.9)
                    square(size: 5, inset: 0.86, radius: 0.38)
                    square(size: 5, inset: 1.6, radius: 0.28)
                } else {
                    square(size: 1, inset: 0.07, radius: 0.2)
                }
            }
        }

        return path
    }

    private static let pattern = [
        "O     ## #   ## # O",
        "       #   ##   #",
        "      # ##  ###",
        "        #  #  ##",
        "      ##  # #  ##",
        "        ##  #",
        "## # # # #### # # ## ##",
        " #  ##   #   #  ## # #",
        "# # ### ## #   #    ###",
        "  ##     # ### ## ##",
        "##  # ##   ##   #   # #",
        "#  # ##  ##  # ## ###",
        "  #    ## # #   ##  # #",
        " ## ## #    ####   ## #",
        "#   # ## ## #   ###   #",
        "        #  #  ##  ## #",
        "      ## ####  # #   ##",
        "        #   ###  # ##",
        "O     # # # #   ## # ##",
        "      ## #    ##  ## #",
        "       # # ##  # ##   #",
        "      #   # # ##   ##",
        "      ###   #   ## # ##",
    ]
}
