import XCTest

extension WorkspaceScreens {
    func review_request() throws {
        settings("Workspace…")
        try save("workspace/review_a_request", "pending_request", showing: "Approve")
    }
}
