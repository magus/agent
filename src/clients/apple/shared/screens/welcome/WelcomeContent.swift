import SwiftUI

struct WelcomeContent: View {
    let timing: WelcomeTiming
    let create: ActionButton
    let join: ActionButton
    let pending: Bool
    let checking: Bool
    let show_fallback: Bool
    @Binding var layout: WelcomeLayout

    #if os(macOS)
    @ScaledMetric(relativeTo: .largeTitle) private var title_size = 34.0
    #endif

    var body: some View {
        let hide_choices = checking || !timing.show_choices || timing.label < 0.5

        GeometryReader { viewport in
            let size = min(viewport.size.width * 0.516, viewport.size.height * 0.31, 256)
            VStack(spacing: 0) {
                VStack(spacing: size * 0.31) {
                    Color.clear
                        .frame(width: size, height: size)
                        .overlay {
                            if show_fallback { fallback_icon(size) }
                        }
                        .onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: { layout.icon = $0 }

                    Text("Agent")
                        #if os(macOS)
                        .font(.system(size: title_size, weight: .bold))
                        #else
                        .font(.largeTitle.bold())
                        #endif
                        .accessibilityAddTraits(.isHeader)
                        .blur(radius: timing.title_blur)
                        .opacity(timing.title_opacity)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .allowsHitTesting(false)

                Group {
                    if hide_choices {
                        // Measure both landing points before the pearls arrive.
                        choices
                            .hidden()
                            .accessibilityElement(children: .ignore)
                            .accessibilityHidden(true)
                            .allowsHitTesting(false)
                    } else {
                        choices
                            .disabled(pending)
                    }
                }
                .frame(maxWidth: 320, minHeight: 96)
                .overlay { if checking { ProgressView() } }
            }
            .padding(24)
        }
        // The keyboard belongs to the sheet. Keep Agent anchored behind it.
        .ignoresSafeArea(.keyboard)
    }

    private func fallback_icon(_ icon_size: CGFloat) -> some View {
        let shape = RoundedRectangle(cornerRadius: icon_size * 0.22, style: .continuous)

        return Image(decorative: "WelcomeIcon")
            .resizable()
            .scaledToFit()
            .frame(width: icon_size, height: icon_size)
            .overlay {
                Image(decorative: "WelcomeFinish")
                    .resizable()
                    .blendMode(.overlay)
            }
            .compositingGroup()
            .clipShape(shape)
            .overlay {
                shape.strokeBorder(
                    LinearGradient(
                        colors: [.white.opacity(0.22), .clear, .black.opacity(0.7)],
                        startPoint: .top,
                        endPoint: .bottom
                    ),
                    lineWidth: 0.7
                )
            }
            .shadow(color: .black.opacity(0.5), radius: 1, y: 1)
            .shadow(color: .black.opacity(0.32), radius: icon_size * 0.035, y: icon_size * 0.02)
    }

    private var choices: some View {
        VStack(spacing: 12) {
            choice(create, frame: $layout.create)
            choice(join, frame: $layout.join)
        }
    }

    private func choice(_ button: ActionButton, frame: Binding<CGRect>) -> some View {
        // Keep the same button under the pointer while its pearl finishes expanding.
        // Swapping the button here can drop a press that has already started.
        button
            .onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: { frame.wrappedValue = $0 }
            .mask {
                if timing.finish(primary: button.prominent) < 1 {
                    Capsule().frame(width: timing.width(of: frame.wrappedValue, primary: button.prominent))
                } else {
                    Rectangle().padding(-48)
                }
            }
    }
}
