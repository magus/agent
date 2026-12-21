import SwiftUI

struct DeviceSummary<Status: View>: View {
    let name: String
    let symbol: String
    var connected = false
    let access: DeviceAccess
    var editor: DeviceNameField? = nil
    @ViewBuilder let status: () -> Status

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: 10) {
            Image(systemName: symbol)
                .font(.caption2)
                .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
                .foregroundStyle(connected ? Color.green : Color.secondary)
                .accessibilityHidden(true)

            VStack(alignment: .leading, spacing: 4) {
                ViewThatFits(in: .horizontal) {
                    HStack(spacing: 8) {
                        title.fixedSize()
                        Spacer(minLength: 0)
                        DeviceBadges(access: access)
                    }
                    VStack(alignment: .leading, spacing: 6) {
                        title.fixedSize(horizontal: false, vertical: true)
                        DeviceBadges(access: access)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                // Keep the original text baseline and the space above the status while editing.
                .opacity(editor == nil ? 1 : 0)
                .accessibilityHidden(editor != nil)
                .overlay(alignment: .leadingFirstTextBaseline) { editor }

                status()
                    .font(.subheadline)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
    }

    private var title: some View {
        Text(verbatim: name).font(.headline)
    }
}
