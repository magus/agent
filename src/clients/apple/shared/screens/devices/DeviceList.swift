import Foundation

struct DeviceList: Decodable {
    let viewer_id: String
    var request_by_id: [String: Request]
    var access_by_device: [String: DeviceAccess]
    var name_by_device: [String: String]
    let last_contact_by_device: [String: TimeInterval]

    mutating func set_details(_ details: DeviceDetails, for id: String) {
        name_by_device[id] = details.name
        access_by_device[id] = details.access
    }

    struct Request: Decodable {
        struct Sender: Decodable {
            let name: String
        }

        let device: Sender
        let access: DeviceAccess
        let expires_at: TimeInterval

        func minutes_remaining(at date: Date) -> Int {
            let remaining = expires_at - date.timeIntervalSince1970
            return max(0, Int(ceil(remaining / 60)))
        }
    }

    var pending_list: [Dictionary<String, Request>.Element] {
        request_by_id.sorted { left, right in
            if left.value.expires_at == right.value.expires_at { return left.key < right.key }
            return left.value.expires_at < right.value.expires_at
        }
    }

    struct Member: Identifiable {
        let id: String
        let details: DeviceDetails
        let this_device: Bool
        let connected: Bool
        let last_seen: Date?

        func precedes(_ other: Member) -> Bool {
            if connected != other.connected { return connected }
            if !connected && last_seen != other.last_seen {
                return (last_seen ?? .distantPast) > (other.last_seen ?? .distantPast)
            }
            let order = details.name.localizedStandardCompare(other.details.name)
            return order == .orderedSame ? id < other.id : order == .orderedAscending
        }
    }

    func members(at date: Date) -> [Member] {
        access_by_device.map { id, access in
            let name = name_by_device[id] ?? "Device"
            let last_seen = last_contact_by_device[id].map(Date.init(timeIntervalSince1970:))
            let recent = last_seen.map { date.timeIntervalSince($0) < 60 } ?? false
            return Member(
                id: id,
                details: DeviceDetails(name: name, access: access),
                this_device: id == viewer_id,
                connected: id == viewer_id || recent,
                last_seen: last_seen
            )
        }
        .sorted { $0.precedes($1) }
    }

    var only_admin: Bool {
        access_by_device.values.count(where: { $0.admin }) == 1
    }
}

struct DeviceAccess: Codable, Equatable {
    var admin: Bool
    var tool: Bool
}

struct DeviceDetails: Codable, Equatable {
    var name: String
    var access: DeviceAccess
}
