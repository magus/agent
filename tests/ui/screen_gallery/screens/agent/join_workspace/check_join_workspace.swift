import AppKit
import ApplicationServices

@MainActor
func check_join_workspace(in directory: URL) async throws {
    func button(_ title: String) -> AXUIElement {
        wait_for(title) { role($0) == "AXButton" && labels($0).contains(title) }
    }

    func press(_ title: String) {
        check(AXUIElementPerformAction(button(title), kAXPressAction as CFString), "press " + title)
    }

    func enter(_ text: String, in field: AXUIElement) {
        check(AXUIElementSetAttributeValue(field, kAXFocusedAttribute as CFString, kCFBooleanTrue), "focus field")
        let source = CGEventSource(stateID: .privateState)
        for unit in text.utf16 {
            var character = unit
            for down in [true, false] {
                guard let event = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: down) else {
                    fail("Could not create text input event")
                }
                event.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
                event.postToPid(pid)
            }
        }
    }

    func capture(_ state: String) async throws {
        try await capture_screen(to: directory.appendingPathComponent(state + "/macos.png"))
    }

    func open_invite(_ id: String) throws {
        let event = NSAppleEventDescriptor(
            eventClass: AEEventClass(kInternetEventClass), eventID: AEEventID(kAEGetURL),
            targetDescriptor: NSAppleEventDescriptor(processIdentifier: pid),
            returnID: AEReturnID(kAutoGenerateReturnID), transactionID: AETransactionID(kAnyTransactionID)
        )
        let url = NSAppleEventDescriptor(string: "agent://workspace/invite/" + id)
        event.setParam(url, forKeyword: AEKeyword(keyDirectObject))
        _ = try event.sendEvent(options: [.noReply], timeout: 5)
    }

    press("Join workspace")
    guard attribute(button("Request access"), kAXEnabledAttribute) as? Bool == false else {
        fail("An empty invite enabled enrollment")
    }
    try await capture("initial")

    let field = wait_for("Invite link field") { role($0) == "AXTextField" && labels($0).contains("Invite link") }
    enter("agent://workspace/invite/0000", in: field)
    _ = wait_for("entered invite") { role($0) == "AXTextField" && labels($0).contains("agent://workspace/invite/0000") }
    guard attribute(button("Request access"), kAXEnabledAttribute) as? Bool == false else {
        fail("Invalid invite enabled Request access")
    }

    try await capture("invite_partial")

    try open_invite("00000000-0000-4000-8000-000000000002")
    _ = button("Failed to load workspace")
    try await capture("unavailable")
    try open_invite("00000000-0000-4000-8000-000000000002")
    _ = wait_for("Tool grant") { labels($0).contains("Tool") }
    guard attribute(button("Request access"), kAXEnabledAttribute) as? Bool == true else {
        fail("Tool invites should work on Mac")
    }

    try open_invite("00000000-0000-4000-8000-000000000001")
    _ = wait_for("Workspace name") { labels($0).contains("Join Studio") }
    _ = wait_for("invite note") { labels($0).contains("A workspace admin needs to approve your request.") }
    try await capture("invite")
    press("Request access")
    _ = button("Failed to request access")
    try await capture("failed")
    press("Request access")
    press("Join workspace")
    press("Use a secret key")
    let key = wait_for("Secret key field") { role($0) == "AXTextField" && labels($0).contains("Secret key") }
    guard attribute(button("Link device"), kAXEnabledAttribute) as? Bool == false else {
        fail("An empty secret key enabled Link device")
    }
    try await capture("key_input")
    enter("JoinGallery", in: key)
    try await capture("key_partial")
    enter("FixtureOnly", in: key)
    _ = button("Failed to load workspace")
    try await capture("key_unavailable")
    press("Failed to load workspace")
    press("Use an invite")
    press("Use a secret key")
    let retry_key = wait_for("Secret key field") { role($0) == "AXTextField" && labels($0).contains("Secret key") }
    enter("JoinGalleryFixtureOnly", in: retry_key)
    _ = wait_for("key preview") { labels($0).contains("Join Studio") }
    _ = wait_for("Admin grant") { labels($0).contains("Admin") }
    _ = wait_for("key note") { labels($0).contains("This device can join without approval.") }
    try await capture("key")
    press("Link device")
    _ = button("Failed to link device")
    try await capture("key_failed")
    press("Failed to link device")
    press("Link device")
    _ = wait_for("Welcome after linking") { element in
        role(element) == "AXWindow" && !elements(element).contains { role($0) == "AXSheet" }
            && elements(element).contains { role($0) == "AXButton" && labels($0).contains("Join workspace") }
    }
}
