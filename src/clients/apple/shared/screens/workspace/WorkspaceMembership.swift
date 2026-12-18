import Foundation

struct WorkspaceMembership: Decodable, Identifiable {
    let id: String
    let name: String
    let admin: Bool
    let tool: Bool
    let device_name: String
}
