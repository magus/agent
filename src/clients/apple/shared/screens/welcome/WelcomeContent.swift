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
        let hide_choices = !timing.show_choices || timing.label < 0.5

        GeometryReader { viewport in
            let size = min(viewport.size.width * 0.516, viewport.size.height * 0.31, 256)
            VStack(spacing: 0) {
                VStack(spacing: size * 0.31) {
                    Color.clear
                        .frame(width: size, height: size)
                        .overlay {
                            if show_fallback { fallback_icon(size).accessibilityHidden(true) }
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

                ZStack {
                    if checking {
                        LoadingSkeleton(label: "Loading workspaces") { choices }
                            .transition(.opacity)
                    } else if hide_choices {
                        // Measure both landing points before the pearls arrive.
                        choices
                            .hidden()
                            .accessibilityElement(children: .ignore)
                            .accessibilityHidden(true)
                            .allowsHitTesting(false)
                    } else {
                        choices
                            .disabled(pending)
                            .transition(.opacity)
                    }
                }
                .frame(maxWidth: 320, minHeight: 96)
                .animation(.interaction, value: checking)
            }
            .padding(24)
        }
        // The keyboard belongs to the sheet. Keep Agent anchored behind it.
        .ignoresSafeArea(.keyboard)
    }

    @ViewBuilder private func fallback_icon(_ icon_size: CGFloat) -> some View {
        if let still = Self.still {
            // The 640 px Metal frame includes the shadow around the 512 px tile.
            let side = icon_size * 640 / 512
            still.resizable().frame(width: side, height: side)
        } else {
            Image(decorative: "WelcomeIcon")
                .resizable()
                .clipShape(.rect(cornerRadius: icon_size * 0.22, style: .continuous))
        }
    }

    #if os(macOS)
    private static let still = NSImage(named: "WelcomeStill").map { Image(nsImage: $0) }
    #else
    private static let still = UIImage(named: "WelcomeStill").map { Image(uiImage: $0) }
    #endif

    private var choices: some View {
        VStack(spacing: 12) {
            choice(create, frame: $layout.create)
            choice(join, frame: $layout.join)
        }
    }

    @ViewBuilder private func choice(_ button: ActionButton, frame: Binding<CGRect>) -> some View {
        let measured = button.onGeometryChange(for: CGRect.self) { $0.frame(in: .global) } action: {
            frame.wrappedValue = $0
        }

        if checking {
            let opacity = button.prominent ? 0.19 : 0.13
            measured.hidden().overlay { Capsule().fill(.primary.opacity(opacity)) }
        } else {
            // Keep the same button under the pointer while its pearl finishes expanding.
            // Swapping the button here can drop a press that has already started.
            measured.mask {
                if timing.finish(primary: button.prominent) < 1 {
                    Capsule().frame(width: timing.width(of: frame.wrappedValue, primary: button.prominent))
                } else {
                    Rectangle().padding(-48)
                }
            }
        }
    }
}
