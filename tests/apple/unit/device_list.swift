import Foundation

@main
struct DeviceListTest {
    static func main() {
        let now = Date(timeIntervalSince1970: 10_000)
        let owner = DeviceAccess(admin: true, tool: false)
        let member = DeviceAccess(admin: false, tool: false)
        let sender = DeviceList.Request.Sender(name: "Phone")
        let first = DeviceList.Request(device: sender, access: member, expires_at: 10_060)
        let second = DeviceList.Request(device: sender, access: member, expires_at: 10_061)
        let list = DeviceList(
            workspace_name: "Bay",
            viewer_id: "viewer",
            request_by_id: ["c": first, "b": second, "a": second],
            access_by_device: [
                "viewer": owner, "ten": member, "recent": member, "old": member, "unknown": member,
            ],
            name_by_device: [
                "viewer": "Mac 2", "ten": "Mac 10", "recent": "Zulu", "old": "Alpha",
            ],
            last_contact_by_device: ["ten": 9_941, "recent": 9_940, "old": 9_939]
        )
        precondition(list.pending_list.map(\.key) == ["c", "a", "b"])
        precondition(second.minutes_remaining(at: now) == 2)
        precondition(first.minutes_remaining(at: now) == 1)
        precondition(first.minutes_remaining(at: now.addingTimeInterval(60)) == 0)

        let members = list.members(at: now)
        precondition(members.last?.details.name == "Device")
        precondition(members.map(\.id) == ["viewer", "ten", "recent", "old", "unknown"])
        precondition(members.filter(\.connected).map(\.id) == ["viewer", "ten"])
        precondition(list.members(at: now.addingTimeInterval(1)).filter(\.connected).map(\.id) == ["viewer"])
        precondition(list.only_admin)

        var draft = DeviceEdit(members[0])
        precondition(!draft.changed)
        draft.updated.name = "  Mac 2  "
        precondition(!draft.changed)
        draft.updated.name = "Mac 3"
        precondition(draft.changed)
        draft.updated.name = draft.previous.name
        draft.updated.access.admin = false
        precondition(draft.changed && draft.removes_admin && !draft.removes_tool)

        for name in ["", " \n", "a\tb", String(repeating: "💻", count: 65)] {
            draft.updated.name = name
            precondition(!draft.valid)
        }
        for name in ["  John’s MacBook Pro  ", "王秀英", "نور الهدى", String(repeating: "💻", count: 64)] {
            draft.updated.name = name
            precondition(draft.valid)
        }
    }
}
