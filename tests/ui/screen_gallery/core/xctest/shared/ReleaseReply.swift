import XCTest

extension ScreenCapture {
    // The isolated service waits for this file before it answers the request.
    func release_reply(_ name: String) throws {
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let marker = documents.appendingPathComponent("\(name).checked")
        try Data().write(to: marker)
    }
}
