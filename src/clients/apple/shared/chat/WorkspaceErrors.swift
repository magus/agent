struct WorkspaceErrors {
    private(set) var revision = 0
    var general: String?
    var by_conversation: [String: String] = [:]

    mutating func workspace_changed() {
        revision += 1
        general = nil
        by_conversation.removeAll()
    }

    mutating func record(_ message: String, conversation: String?, started_at revision: Int) {
        guard self.revision == revision else { return }
        if let conversation {
            by_conversation[conversation] = message
        } else {
            general = message
        }
    }
}
