import Foundation

struct DeviceEdit: Identifiable, Encodable {
    let device_id: String
    let previous: DeviceDetails
    var updated: DeviceDetails
    var recovery_key: String?

    init(_ member: DeviceList.Member) {
        device_id = member.id
        previous = member.details
        updated = member.details
    }

    var id: String { device_id }
    var removes_admin: Bool { previous.access.admin && !updated.access.admin }
    var removes_tool: Bool { previous.access.tool && !updated.access.tool }

    var trimmed_name: String {
        updated.name.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    var changed: Bool {
        trimmed_name != previous.name || updated.access != previous.access
    }

    var valid: Bool {
        let name = trimmed_name
        return !name.isEmpty && name.unicodeScalars.count <= 64
            && !name.unicodeScalars.contains { $0.properties.generalCategory == .control }
    }

    enum Result: String, Decodable {
        case saved, name_taken, changed, key_mismatch
    }
}
