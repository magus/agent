import SwiftUI

struct DeviceListSkeleton: View {
    var body: some View {
        LoadingSkeleton(label: "Loading devices") {
            VStack(alignment: .leading, spacing: 0) {
                row(name_length: 10, status_length: 13, badge: true)
                row(name_length: 13, status_length: 10, badge: true)
                row(name_length: 9, status_length: 18, badge: false)
            }
            .redacted(reason: .placeholder)
        }
    }

    @ViewBuilder private func row(name_length: Int, status_length: Int, badge: Bool) -> some View {
        HStack(spacing: 8) {
            DeviceSummary(
                name: String(repeating: "0", count: name_length),
                symbol: "circle.fill",
                access: DeviceAccess(admin: false, tool: badge)
            ) {
                Text(verbatim: String(repeating: "0", count: status_length))
                    .opacity(0.8)
            }
            .lineLimit(1)

            DeviceIcon("pencil")
                .unredacted()
                .foregroundStyle(.tertiary)
        }
        .padding(.vertical, 12)

        Divider()
    }
}
