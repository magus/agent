import AppKit
import ApplicationServices

@MainActor
func welcome(in gallery: URL) async throws {
    let directory = gallery.appendingPathComponent("agent/splash")

    _ = wait_for("Service unavailable") { labels($0).contains("Service unavailable") }
    let retry = wait_for("Retry") { role($0) == "AXButton" && labels($0).contains("Retry") }
    try await capture_screen(to: directory.appendingPathComponent("startup_error/macos.png"))

    check(AXUIElementPerformAction(retry, kAXPressAction as CFString), "retry startup")
    assert_welcome()
    try await capture_screen(to: directory.appendingPathComponent("initial/macos.png"))
}
