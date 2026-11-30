@main
enum WorkspaceErrorsCheck {
    static func main() {
        var errors = WorkspaceErrors()
        let first_visit = errors.revision
        errors.record("First error", conversation: "chat", started_at: first_visit)
        precondition(errors.by_conversation["chat"] == "First error")
        precondition(errors.general == nil)

        // A pending request from the first visit finishes after switching away and back.
        errors.workspace_changed()
        errors.workspace_changed()
        errors.record("Late stop", conversation: "chat", started_at: first_visit)
        errors.record("Late connection", conversation: nil, started_at: first_visit)
        precondition(errors.by_conversation.isEmpty && errors.general == nil)

        errors.record("Current error", conversation: nil, started_at: errors.revision)
        precondition(errors.general == "Current error")
    }
}
