import AppKit
import ApplicationServices

@MainActor
func legacy_link(in directory: URL) async throws {
    let event = NSAppleEventDescriptor(
        eventClass: AEEventClass(kInternetEventClass),
        eventID: AEEventID(kAEGetURL),
        targetDescriptor: NSAppleEventDescriptor(processIdentifier: pid),
        returnID: AEReturnID(kAutoGenerateReturnID),
        transactionID: AETransactionID(kAnyTransactionID)
    )
    event.setParam(NSAppleEventDescriptor(string: "agent-workspace://link/old"), forKeyword: AEKeyword(keyDirectObject))
    _ = try event.sendEvent(options: [.noReply], timeout: 5)
    try await Task.sleep(for: .milliseconds(500))
    assert_welcome()
}
