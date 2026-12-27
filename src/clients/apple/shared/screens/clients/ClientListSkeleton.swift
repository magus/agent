import SwiftUI

struct ClientListSkeleton: View {
    var body: some View {
        LoadingSkeleton(label: "Loading clients") {
            VStack(alignment: .leading, spacing: 0) {
                row(name_length: 6, status_length: 12)
                row(name_length: 9, status_length: 20)
                row(name_length: 5, status_length: 17)
            }
            .redacted(reason: .placeholder)
        }
    }

    @ViewBuilder private func row(name_length: Int, status_length: Int) -> some View {
        ClientRow(
            name: String(repeating: "0", count: name_length),
            status: String(repeating: "0", count: status_length)
        )
        .lineLimit(1)
        Divider()
    }
}
