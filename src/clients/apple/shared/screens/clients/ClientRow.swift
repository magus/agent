import SwiftUI

struct ClientRow: View {
    let name: String
    let status: String

    @Environment(\.redactionReasons) private var redaction_reasons

    var body: some View {
        HStack(spacing: 8) {
            VStack(alignment: .leading, spacing: 4) {
                Text(verbatim: name).font(.headline)
                Text(verbatim: status)
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
            }
            .multilineTextAlignment(.leading)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)

            ListIcon("chevron.forward")
                .foregroundStyle(redaction_reasons.isEmpty ? .secondary : .tertiary)
                .unredacted()
                .accessibilityHidden(true)
        }
        .padding(.vertical, 12)
        .contentShape(.rect)
    }
}
