import Foundation

struct DeviceConnection: Decodable, Identifiable, Equatable {
    let id: String
    let name: String
    let reported_name: String
    let name_override: String?
    let address: String
    let outgoing: Bool
    let incoming: Bool
    let pending: Bool
    let blocked: Bool
    let discovered: Bool
    let status: String
}

struct DeviceList: Decodable, Equatable {
    var name = ""
    var can_invite = false
    var device_list: [DeviceConnection] = []
}
