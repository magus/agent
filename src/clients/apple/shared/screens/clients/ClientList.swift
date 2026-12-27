import Foundation

struct ClientList: Decodable {
    let client_by_id: [String: Client]

    @MainActor
    static func load(workspace_id: String) async -> Self? {
        await workspace_request(["action": "workspace_clients", "workspace_id": workspace_id])
    }

    struct Client: Decodable {
        let name: String
        let pairing: Pairing?
        let last_seen: TimeInterval?
    }

    struct Pairing: Decodable {
        let code: String
        let expires_at: TimeInterval
    }

    struct Entry: Identifiable {
        let id: String
        let name: String
        let code: String?
        let last_seen: Date?

        var pairing: Bool { code != nil }

        func precedes(_ other: Entry) -> Bool {
            if pairing != other.pairing { return pairing }
            if last_seen != other.last_seen {
                return (last_seen ?? .distantPast) > (other.last_seen ?? .distantPast)
            }
            let order = name.localizedStandardCompare(other.name)
            return order == .orderedSame ? id < other.id : order == .orderedAscending
        }

        func status(at date: Date) -> String {
            if let code { return "Pairing · \(code)" }
            guard let last_seen else { return "Unpaired" }
            if date.timeIntervalSince(last_seen) < 60 { return "Last seen just now" }
            return "Last seen \(last_seen.formatted(.relative(presentation: .numeric)))"
        }
    }

    func entries(at date: Date) -> [Entry] {
        client_by_id.map { id, client in
            let live = client.pairing.flatMap { $0.expires_at > date.timeIntervalSince1970 ? $0 : nil }
            return Entry(
                id: id,
                name: client.name,
                code: live?.code,
                last_seen: client.last_seen.map(Date.init(timeIntervalSince1970:))
            )
        }
        .sorted { $0.precedes($1) }
    }
}
