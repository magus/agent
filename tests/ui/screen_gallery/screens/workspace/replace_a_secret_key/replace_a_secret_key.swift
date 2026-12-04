import XCTest

extension WorkspaceScreens {
    func replace_key() throws {
        app.buttons["Replace secret key"].tap()
        try save("workspace/replace_a_secret_key", "replace_secret_key", showing: "The old key will stop working. Linked devices keep their access.")
        app.buttons["Back"].tap()
    }
}
