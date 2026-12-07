import SwiftUI

struct Welcome: View {
    var create_workspace: () -> Void = {}
    var join_workspace: () -> Void = {}

    @State private var availability = Availability.checking
    @State private var attempt = 0
    #if os(macOS)
    @ScaledMetric(relativeTo: .largeTitle) private var title_size = 34.0
    #endif

    var body: some View {
        GeometryReader { viewport in
            let icon_size = min(viewport.size.width * 0.516, viewport.size.height * 0.31, 256)

            VStack(spacing: 0) {
                VStack(spacing: icon_size * 0.31) {
                    let shape = RoundedRectangle(cornerRadius: icon_size * 0.22, style: .continuous)

                    Image(decorative: "WelcomeIcon")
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

                    Text("Agent")
                        #if os(macOS)
                        .font(.system(size: title_size, weight: .bold))
                        #else
                        .font(.largeTitle.bold())
                        #endif
                        .accessibilityAddTraits(.isHeader)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)

                VStack(spacing: 8) {
                    switch availability {
                    case .checking:
                        ProgressView()

                    case .available:
                        VStack(spacing: 12) {
                            WelcomeButton("Create workspace", prominent: true, action: create_workspace)
                            WelcomeButton("Join workspace", action: join_workspace)
                        }

                    case .unavailable:
                        Text("Service unavailable")
                            .frame(minHeight: 44)

                        WelcomeButton("Retry") {
                            availability = .checking
                            attempt += 1
                        }
                    }
                }
                .frame(maxWidth: 320, minHeight: 96)
            }
            .padding(24)
        }
        .background { WelcomeBackground() }
        .task(id: attempt) {
            let available = await check_workspace_service()
            guard !Task.isCancelled else { return }
            availability = available ? .available : .unavailable
        }
    }

    private enum Availability {
        case checking, available, unavailable
    }
}

private struct WelcomeButton: View {
    @Environment(\.colorScheme) private var color_scheme
    let title: LocalizedStringKey
    let prominent: Bool
    let action: () -> Void

    init(_ title: LocalizedStringKey, prominent: Bool = false, action: @escaping () -> Void) {
        self.title = title
        self.prominent = prominent
        self.action = action
    }

    var body: some View {
        let prominent_label = color_scheme == .dark ? Color.black : Color.white
        let button = Button(action: action) {
            Text(title)
                #if os(macOS)
                .font(.title2.weight(.medium))
                #else
                .font(.body.weight(.medium))
                #endif
                .foregroundStyle(prominent ? prominent_label : Color.primary)
                .frame(maxWidth: .infinity, minHeight: 44)
        }
        .buttonBorderShape(.capsule)

        if #available(iOS 26, macOS 26, *) {
            #if os(macOS)
            button.buttonStyle(MacWelcomeButtonStyle(prominent: prominent))
            #else
            if prominent {
                button.buttonStyle(.glassProminent).tint(.primary)
            } else {
                button.buttonStyle(.glass)
            }
            #endif
        } else if prominent {
            button.buttonStyle(.borderedProminent).tint(.primary)
        } else {
            button.buttonStyle(.bordered)
        }
    }
}
