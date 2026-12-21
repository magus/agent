import SwiftUI

struct ActionButton: View {
    @Environment(\.colorScheme) private var color_scheme
    @Environment(\.isEnabled) private var is_enabled
    let title: LocalizedStringKey
    let prominent: Bool
    let role: ButtonRole?
    let working: Bool
    let action: () -> Void

    init(
        _ title: LocalizedStringKey,
        prominent: Bool = false,
        role: ButtonRole? = nil,
        working: Bool = false,
        action: @escaping () -> Void
    ) {
        self.title = title
        self.prominent = prominent
        self.role = role
        self.working = working
        self.action = action
    }

    var body: some View {
        styled_button
            .overlay {
                if prominent && !is_enabled && !working {
                    button_title
                        .padding(.horizontal, 16)
                        .foregroundStyle(Color(white: color_scheme == .dark ? 0.17 : 0.91))
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .background(Color(white: color_scheme == .dark ? 0.59 : 0.35), in: Capsule())
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                }
            }
    }

    @ViewBuilder private var styled_button: some View {
        let button = Button(role: role, action: action) {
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
                button.buttonStyle(.glassProminent).tint(role == .destructive ? Self.destructive_tint : .primary)
            } else {
                button.buttonStyle(.glass)
            }
            #endif
        } else if prominent {
            button.buttonStyle(.borderedProminent).tint(role == .destructive ? Self.destructive_tint : .primary)
        } else {
            button.buttonStyle(.bordered)
        }
    }

    var button_title: some View {
        Text(title)
            #if os(macOS)
            .font(.title2.weight(.medium))
            #else
            .font(.body.weight(.medium))
            #endif
    }

    static let destructive_tint = Color(red: 0.78, green: 0.16, blue: 0.14)

    private var prominent_label: Color {
        if role == .destructive { return .white }
        #if os(iOS)
        if working && !is_enabled { return .primary }
        #endif
        return color_scheme == .dark ? .black : .white
    }
}
