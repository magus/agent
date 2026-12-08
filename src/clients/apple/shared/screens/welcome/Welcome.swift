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
                            ActionButton("Create workspace", prominent: true, action: create_workspace)
                            ActionButton("Join workspace", action: join_workspace)
                        }

                    case .unavailable:
                        Text("Service unavailable")
                            .frame(minHeight: 44)

                        ActionButton("Retry") {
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
            guard availability == .checking else { return }
            let available = await check_workspace_service()
            guard !Task.isCancelled else { return }
            availability = available ? .available : .unavailable
        }
    }

    private enum Availability {
        case checking, available, unavailable
    }
}
