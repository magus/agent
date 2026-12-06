import Foundation
import SwiftUI
import Darwin

@main
struct NativeMain {
    static func main() {
        if CommandLine.argc > 1 {
            run_command()
        }
        AgentApp.main()
    }

    private static func run_command() -> Never {
        let executable = Bundle.main.bundleURL.appendingPathComponent("Contents/MacOS/agent_service")
        execv(executable.path, CommandLine.unsafeArgv)
        fputs("Could not start Agent command: \(String(cString: strerror(errno)))\n", stderr)
        exit(1)
    }
}
