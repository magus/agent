import Foundation

struct WorkspaceMembership: Decodable, Identifiable {
    let id: String
    var name: String
    var admin: Bool
    var tool: Bool
    var device_name: String

    var device: DeviceDetails {
        get { DeviceDetails(name: device_name, access: DeviceAccess(admin: admin, tool: tool)) }
        set {
            device_name = newValue.name
            admin = newValue.access.admin
            tool = newValue.access.tool
        }
    }
}
