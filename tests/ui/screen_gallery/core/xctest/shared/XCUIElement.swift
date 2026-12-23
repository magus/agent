import XCTest

extension XCUIElement {
    // Mac tests use a shorter interval between mouse down and mouse up.
    func short_click() {
        press(forDuration: 0.02)
    }

    func dismiss_toast() {
        // XCTest can find the toast while a click still reaches the sheet underneath.
        let ready = isHittable || wait(for: \.isHittable, toEqual: true, timeout: 2)
        XCTAssertTrue(ready, "The toast did not accept input")

        #if os(macOS)
        short_click()
        #else
        tap()
        #endif

        // Check before the toast's four-second timer can hide a missed tap.
        XCTAssertTrue(disappears(within: 1), "The toast stayed visible after dismissal")
    }

    func appears(within timeout: TimeInterval) -> Bool {
        wait_for_presence(true, within: timeout)
    }

    func disappears(within timeout: TimeInterval) -> Bool {
        wait_for_presence(false, within: timeout)
    }

    private func wait_for_presence(_ present: Bool, within timeout: TimeInterval) -> Bool {
        let deadline = ProcessInfo.processInfo.systemUptime + timeout
        if exists == present { return true }

        // Check quick replies and the 350 ms Join lookup before XCTest's first poll.
        for interval in [0.15, 0.30] {
            let delay = min(interval, deadline - ProcessInfo.processInfo.systemUptime)
            guard delay > 0 else { return false }
            Thread.sleep(forTimeInterval: delay)
            if exists == present { return true }
        }

        let remaining = deadline - ProcessInfo.processInfo.systemUptime
        guard remaining > 0 else { return false }
        if present {
            return waitForExistence(timeout: remaining)
        }
        return waitForNonExistence(timeout: remaining)
    }
}
