import XCTest

@MainActor
final class LaunchScreens: ScreenCapture {
    func test_onboarding() throws {
        try launch_fixture("fresh")
        try save("workspace/set_up_a_workspace", "first_launch", showing: "Create workspace")
    }

    func test_startup() throws {
        try launch_fixture("startup")
        try save("workspace/set_up_a_workspace", "startup_error", showing: "Try Again")
    }
}

extension WorkspaceScreens {
    func link_workspace() throws {
        app.buttons["Link workspace"].tap()
        try save("workspace/set_up_a_workspace", "link_workspace", showing: "Request access")
        app.buttons["Use a secret key"].tap()
        try save("workspace/set_up_a_workspace", "use_secret_key", showing: "Link device")
        app.buttons["Back"].tap()
        app.buttons["Back"].tap()
        app.buttons["Close"].tap()
    }

    func save_key() throws {
        settings("Workspace…")
        app.buttons["Create workspace"].tap()
        try save("workspace/set_up_a_workspace", "save_secret_key", showing: "I saved my key")
    }
}
