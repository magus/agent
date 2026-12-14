import AppKit
import XCTest

@MainActor
class ScreenCapture: XCTestCase {
    private(set) var app: XCUIApplication!
    private var agent: NSRunningApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false

        // Attach to the instance Rust launched with the isolated service and network sandbox.
        let path = try XCTUnwrap(ProcessInfo.processInfo.environment["AGENT_TEST_MAC_APP"])
        app = XCUIApplication(url: URL(fileURLWithPath: path))
        XCTAssertTrue(app.wait(for: .runningForeground, timeout: 10))

        let running = NSRunningApplication.runningApplications(withBundleIdentifier: "com.iamnoah.agent")
        XCTAssertEqual(running.count, 1)
        agent = try XCTUnwrap(running.first)

        // Window setup runs alongside XCTest startup.
        let window = app.windows.firstMatch
        let frame = CGRect(x: 36, y: 48, width: 1000, height: 740)
        XCTAssertTrue(window.appears(within: 10))
        if window.frame != frame {
            XCTAssertTrue(window.wait(for: \.frame, toEqual: frame, timeout: 10))
        }
        XCTAssertTrue(agent.isActive)
    }

    func open_link(_ url: URL) async throws {
        // A direct sandbox launch does not register the invite scheme with Launch Services.
        let bundle = try XCTUnwrap(agent.bundleURL)
        let recipient = try await NSWorkspace.shared.open(
            [url],
            withApplicationAt: bundle,
            configuration: NSWorkspace.OpenConfiguration()
        )
        XCTAssertEqual(recipient.processIdentifier, agent.processIdentifier)
    }

    @discardableResult
    func save(_ screen: String, _ state: String) throws -> URL {
        let start = ContinuousClock.now
        defer { print("Capture \(screen)/\(state): \(start.duration(to: .now))") }

        let docs = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let directory = docs.appendingPathComponent("gallery/" + screen + "/" + state)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)

        let window = app.windows.firstMatch
        let deadline = Date().addingTimeInterval(8)
        var previous = window.screenshot().pngRepresentation

        repeat {
            Thread.sleep(forTimeInterval: 0.2)
            let png = window.screenshot().pngRepresentation

            if png == previous {
                let image = try XCTUnwrap(NSBitmapImageRep(data: png))
                XCTAssertEqual(image.pixelsWide, 2000)
                XCTAssertEqual(image.pixelsHigh, 1480)
                try png.write(to: directory.appendingPathComponent("macos.png"))
                return directory
            }

            previous = png
        } while Date() < deadline

        XCTFail("Window did not settle for " + screen + "/" + state)
        throw CocoaError(.fileWriteUnknown)
    }
}
