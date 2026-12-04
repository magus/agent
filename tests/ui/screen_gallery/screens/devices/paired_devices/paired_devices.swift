import XCTest

extension WorkspaceScreens {
    func paired_devices() throws {
        settings("Devices…")
        try save("devices/paired_devices", "paired_mac", showing: "Office Mac")
        app.buttons["Pair manually"].tap()
        try save("devices/paired_devices", "manual_pairing", showing: "Request connection")
        app.buttons["Pair manually"].tap()
        app.buttons["Rename Office Mac"].tap()
        try save("devices/paired_devices", "rename_device", showing: "Device name")
        app.buttons["Cancel"].tap()
        app.buttons["Options for Office Mac"].tap()
        app.buttons["Revoke its access"].tap()
        try save("devices/paired_devices", "revoke_access", showing: "Revoke access")
    }
}
