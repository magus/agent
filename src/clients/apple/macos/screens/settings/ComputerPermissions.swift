import Foundation

struct ComputerPermissions: Decodable {
    let accessibility: Bool
    let screen_recording: Bool

    enum Pane: String {
        case accessibility = "--open-accessibility"
        case screen_recording = "--open-screen-recording"
    }

    static func read() async throws -> ComputerPermissions {
        // The running helper can retain a grant after the user revokes it.
        let data = try await run_helper("--permissions")
        return try JSONDecoder().decode(Self.self, from: data)
    }

    static func open(_ pane: Pane) async throws {
        _ = try await run_helper(pane.rawValue)
    }

    private enum HelperError: Error {
        case missing, timed_out, failed
    }

    private static func run_helper(_ argument: String) async throws -> Data {
        guard let executable = Bundle.main.url(forAuxiliaryExecutable: "desktop_service") else {
            throw HelperError.missing
        }

        let directory = URL.applicationSupportDirectory.appending(path: "Agent")
        let output = Pipe()
        let helper = Process()
        helper.executableURL = executable
        helper.arguments = [directory.path, argument]
        helper.standardOutput = output

        try helper.run()
        defer { if helper.isRunning { helper.terminate() } }

        let deadline = ContinuousClock.now + .seconds(3)
        while helper.isRunning {
            guard ContinuousClock.now < deadline else { throw HelperError.timed_out }
            try await Task.sleep(for: .milliseconds(30))
        }

        guard helper.terminationStatus == 0 else { throw HelperError.failed }
        return output.fileHandleForReading.readDataToEndOfFile()
    }
}
