import SwiftUI

struct DebugButton: View {
    let open: () -> Void

    @AppStorage("debug.button.x") private var x = 1.0
    @AppStorage("debug.button.y") private var y = 0.62
    @Environment(\.accessibilityReduceMotion) private var reduce_motion
    @Environment(\.accessibilityReduceTransparency) private var reduce_transparency
    @GestureState private var pressed = false
    @State private var translation: CGSize?
    @State private var hovering = false
    @State private var idle = false

    var body: some View {
        GeometryReader { viewport in
            let dock = DebugDock(size: viewport.size)
            let origin = dock.position(x: x, y: y)
            let center = dock.move(from: origin, by: translation ?? .zero)

            icon
                .scaleEffect(pressed && !reduce_motion ? 0.92 : 1)
                .opacity(idle && !reduce_transparency ? 0.35 : 1)
                .animation(reduce_motion ? nil : .interaction.speed(3), value: pressed)
                .animation(reduce_motion ? nil : .interaction, value: idle)
                .frame(width: 44, height: 44)
                .contentShape(Rectangle())
                .onHover { hovering = $0 }
                .gesture(drag(dock: dock, origin: origin))
                .accessibilityRepresentation {
                    Button("Developer Tools", action: open)
                }
                .position(center)
                .animation(reduce_motion || translation != nil ? nil : .interaction, value: translation == nil)
        }
        #if os(macOS)
        .padding(.top, 32)
        #endif
        .onChange(of: pressed) {
            if !pressed { translation = nil }
        }
        .task(id: hovering || pressed) {
            idle = false
            guard !hovering, !pressed else { return }
            try? await Task.sleep(for: .seconds(2))
            if !Task.isCancelled { idle = true }
        }
    }

    @ViewBuilder private var icon: some View {
        let bug = Image(systemName: "ladybug.fill")
            .font(.system(size: 17, weight: .medium))
            .frame(width: 36, height: 36)

        if #available(macOS 26, iOS 26, *) {
            bug.glassEffect(.regular, in: .circle)
        } else {
            bug.background(.regularMaterial, in: Circle())
        }
    }

    private func drag(dock: DebugDock, origin: CGPoint) -> some Gesture {
        DragGesture(minimumDistance: 0, coordinateSpace: .global)
            .updating($pressed) { _, down, _ in down = true }
            .onChanged { value in
                let delta = value.translation
                if translation != nil || hypot(delta.width, delta.height) > 5 {
                    translation = delta
                }
            }
            .onEnded { value in
                let delta = value.translation
                if translation == nil && hypot(delta.width, delta.height) <= 5 {
                    return open()
                }

                let point = dock.move(from: origin, by: delta)
                let edge = dock.nearest_edge(to: point)
                translation = nil
                x = edge.x
                y = edge.y
            }
    }
}
