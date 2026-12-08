import SwiftUI

struct ActionButton: View {
    @Environment(\.colorScheme) private var color_scheme
    @Environment(\.isEnabled) private var is_enabled
    let title: LocalizedStringKey
    let prominent: Bool
    let working: Bool
    let action: () -> Void

    init(
        _ title: LocalizedStringKey,
        prominent: Bool = false,
        working: Bool = false,
        action: @escaping () -> Void
    ) {
        self.title = title
        self.prominent = prominent
        self.working = working
        self.action = action
    }

    var body: some View {
        styled_button
            .overlay {
                if prominent && !is_enabled && !working {
                    button_title
                        .foregroundStyle(Color(white: color_scheme == .dark ? 0.17 : 0.91))
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .background(Color(white: color_scheme == .dark ? 0.59 : 0.35), in: Capsule())
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
    }

    @ViewBuilder private var styled_button: some View {
        let button = Button(action: action) {
            button_title
                .foregroundStyle(prominent ? prominent_label : Color.primary)
                .frame(maxWidth: .infinity, minHeight: 44)
                .opacity(working ? 0 : 1)
                .overlay {
                    if working {
                        ProgressView().tint(prominent_label)
                    }
                }
        }
        .buttonBorderShape(.capsule)

        if #available(iOS 26, macOS 26, *) {
            #if os(macOS)
            button.buttonStyle(MacGlassButtonStyle(kind: prominent ? .prominent : .regular))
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

    private var button_title: some View {
        Text(title)
            #if os(macOS)
            .font(.title2.weight(.medium))
            #else
            .font(.body.weight(.medium))
            #endif
    }

    private var prominent_label: Color {
        #if os(iOS)
        if working && !is_enabled { return .primary }
        #endif
        return color_scheme == .dark ? .black : .white
    }
}
