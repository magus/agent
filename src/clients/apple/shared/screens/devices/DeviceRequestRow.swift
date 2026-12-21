import SwiftUI

struct DeviceRequestRow: View {
    let request: DeviceList.Request
    let minutes: Int
    let decide: (Bool) -> Void

    var body: some View {
        HStack(spacing: 8) {
            DeviceSummary(name: request.device.name, symbol: "clock", access: request.access) {
                ViewThatFits(in: .horizontal) {
                    HStack(spacing: 12) {
                        pending

                        // Pending sets the line height. Approve keeps its full tap area.
                        approve.fixedSize().frame(height: 0)
                    }
                    .fixedSize()
                    VStack(alignment: .leading, spacing: 4) {
                        pending
                        approve
                    }
                }

                Text(minutes == 1 ? "Expires in 1 minute" : "Expires in \(minutes) minutes")
                    .foregroundStyle(.secondary)
            }

            Button { decide(false) } label: {
                DeviceIcon("xmark")
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Deny request")
            .accessibilityValue(request.device.name)
            .help("Deny request")
        }
        .padding(.vertical, 12)
    }

    private var pending: some View {
        Text("Pending").foregroundStyle(.secondary)
    }

    private var approve: some View {
        Button { decide(true) } label: {
            Text("Approve")
                .fontWeight(.medium)
                .underline()
                .frame(minWidth: 44, minHeight: 44)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityValue(request.device.name)
    }
}
