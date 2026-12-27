import Foundation

@main
struct ClientListTest {
    static func main() {
        let now = Date.now
        let ago = { (seconds: TimeInterval) in now.timeIntervalSince1970 - seconds }
        let request = { (code: String, seconds: TimeInterval) in
            ClientList.Pairing(code: code, expires_at: now.timeIntervalSince1970 + seconds)
        }
        let list = ClientList(client_by_id: [
            "tests": .init(name: "Tests", pairing: nil, last_seen: ago(3_600)),
            "build": .init(name: "Build", pairing: nil, last_seen: ago(120)),
            "nightly": .init(name: "Nightly", pairing: nil, last_seen: ago(59)),
            "docs": .init(name: "Docs", pairing: nil, last_seen: nil),
            "docs 10": .init(name: "Docs 10", pairing: nil, last_seen: nil),
            "docs 2": .init(name: "Docs 2", pairing: nil, last_seen: nil),
            "deploy": .init(name: "Deploy", pairing: request("0916", 30), last_seen: nil),
            "release": .init(name: "Release", pairing: request("4821", 60), last_seen: nil),
        ])

        // Requests come first, then recent clients. Unpaired clients follow by name.
        let ids = { (date: Date) in list.entries(at: date).map(\.id) }
        precondition(ids(now) == ["deploy", "release", "nightly", "build", "tests", "docs", "docs 2", "docs 10"])

        let status = { (id: String, date: Date) in
            list.entries(at: date).first { $0.id == id }!.status(at: date)
        }
        precondition(status("deploy", now) == "Pairing · 0916")
        precondition(status("nightly", now) == "Last seen just now")
        precondition(status("build", now) == "Last seen 2 minutes ago")
        precondition(status("docs", now) == "Unpaired")

        // Each request ends at its own deadline, even without a new reply from the service.
        let first_deadline = now.addingTimeInterval(30)
        precondition(status("deploy", first_deadline) == "Unpaired")
        precondition(ids(first_deadline).first == "release")
        precondition(status("release", first_deadline) == "Pairing · 4821")

        // The service clock can run ahead of this device.
        precondition(status("nightly", now.addingTimeInterval(-600)) == "Last seen just now")
    }
}

// The list decodes a reply here. app_state covers loading it.
func workspace_request<Result: Decodable>(_ fields: [String: String]) async -> Result? { nil }
