import AppKit
import ApplicationServices

@main
struct UIDriver {
    @MainActor
    static func main() async throws {
        alarm(45)
        guard AXIsProcessTrusted() else {
            fail("Accessibility permission is required for the Mac UI tests")
        }

        AXUIElementSetMessagingTimeout(app, 2)
        AXUIElementSetAttributeValue(app, "AXEnhancedUserInterface" as CFString, kCFBooleanTrue)

        _ = wait_for("Agent window") { role($0) == "AXWindow" }
        let name = CommandLine.arguments[2]
        guard let run = gallery_cases[name] else { fail("Unknown Mac gallery case: " + name) }
        let directory = URL(fileURLWithPath: CommandLine.arguments[3])
        try await run(directory)

        guard NSRunningApplication(processIdentifier: pid)?.terminate() == true else {
            fail("Could not quit Agent")
        }
    }
}
