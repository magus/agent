import AppKit
import ApplicationServices

func assert_welcome() {
    guard windows().count == 1, let window = windows().first else { fail("Expected one window") }
    guard attribute(window, kAXTitleAttribute) as? String == "Agent" else { fail("Unexpected window title") }
    for name in ["Create workspace", "Join workspace"] {
        let button = wait_for(name) { role($0) == "AXButton" && labels($0).contains(name) }
        guard attribute(button, kAXEnabledAttribute) as? Bool == true else { fail("\(name) is disabled") }
    }
    guard !elements(window).contains(where: { labels($0).contains("Retry") }) else {
        fail("Retry remained visible after the service recovered")
    }
}
