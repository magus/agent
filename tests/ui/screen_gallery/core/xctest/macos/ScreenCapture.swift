import AppKit
import XCTest

@MainActor
class ScreenCapture: XCTestCase {
    private(set) var app: XCUIApplication!
    private var agent: NSRunningApplication!
    private var backdrop: NSPanel!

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
        backdrop = try place_backdrop(behind: frame)
    }

    override func tearDown() {
        backdrop?.orderOut(nil)
        super.tearDown()
    }

    func start_after_welcome() {
        // The Mac app is already running. Escape ends just the opening animation.
        app.typeKey(.escape, modifierFlags: [])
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
        // Each color must repeat after at least 200 ms. Count the time spent
        // capturing the other color toward that interval.
        var next_black = Date.distantPast
        var next_white = Date.distantPast

        func capture() -> WindowFrame {
            let black = screenshot(window, over: .black, next_capture: &next_black)
            let white = screenshot(window, over: .white, next_capture: &next_white)
            return WindowFrame(black: black, white: white)
        }

        let deadline = Date().addingTimeInterval(8)
        var previous = capture()

        repeat {
            let frame = capture()

            if frame == previous {
                let image = try frame.image()
                XCTAssertEqual(image.pixelsWide, 2000)
                XCTAssertEqual(image.pixelsHigh, 1480)

                let corner = try XCTUnwrap(image.colorAt(x: 0, y: 0))
                XCTAssertGreaterThan(corner.alphaComponent, 0, "The window shadow is missing")
                XCTAssertLessThan(corner.alphaComponent, 1, "The desktop is visible behind the window")

                let png = try XCTUnwrap(image.representation(using: .png, properties: [:]))
                try png.write(to: directory.appendingPathComponent("macos.png"))
                return directory
            }

            previous = frame
        } while Date() < deadline

        XCTFail("Window did not settle for " + screen + "/" + state)
        throw CocoaError(.fileWriteUnknown)
    }

    private func screenshot(
        _ window: XCUIElement,
        over color: NSColor,
        next_capture: inout Date
    ) -> Data {
        backdrop.backgroundColor = color
        backdrop.display()
        CATransaction.flush()

        Thread.sleep(until: next_capture)
        XCTAssertTrue(agent.isActive)
        let png = window.screenshot().pngRepresentation
        next_capture = Date(timeIntervalSinceNow: 0.2)
        return png
    }

    // Place the panel directly under Agent so other windows and their shadows
    // cannot show through the corners. Leave all clicks and focus with Agent.
    private func place_backdrop(behind frame: CGRect) throws -> NSPanel {
        let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        let window_list = try XCTUnwrap(info as? [[String: Any]])
        let window = window_list.first { item in
            guard item[kCGWindowOwnerPID as String] as? pid_t == agent.processIdentifier,
                  item[kCGWindowLayer as String] as? Int == 0,
                  let bounds = item[kCGWindowBounds as String] as? [String: CGFloat] else { return false }
            return CGRect(dictionaryRepresentation: bounds as CFDictionary) == frame
        }
        let id = try XCTUnwrap(window?[kCGWindowNumber as String] as? Int)

        // XCTest measures from the top of the screen. AppKit measures from the bottom.
        let screen = try XCTUnwrap(NSScreen.main)
        var area = frame
        area.origin.y = screen.frame.maxY - frame.maxY
        let panel = NSPanel(
            contentRect: area,
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: false
        )
        // A fading panel would mix the desktop into the first pair.
        panel.animationBehavior = .none
        panel.hidesOnDeactivate = false
        panel.hasShadow = false
        panel.ignoresMouseEvents = true
        panel.backgroundColor = .black
        panel.order(.below, relativeTo: id)
        return panel
    }
}

extension ScreenCapture {
    func save_key(_ screen: String, _ state: String, key: XCUIElement) throws {
        let directory = try save(screen, state)
        let window = app.windows.firstMatch.frame
        let frame = key.frame.offsetBy(dx: -window.minX, dy: -window.minY)
        let bounds = [frame.minX, frame.minY, frame.width, frame.height].map { $0 * 2 }
        try JSONEncoder().encode(bounds).write(to: directory.appendingPathComponent("macos.key.json"))
    }
}
