import CoreGraphics
import Foundation

func stop(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

let process_user = NSUserName()
if process_user != "tests" {
    stop("UI tests must run as tests. This process is running as \(process_user).")
}

guard let session = CGSessionCopyCurrentDictionary() as? [String: Any] else {
    stop("The test process has no graphical login. Sign into tests and switch back to your own desktop.")
}

guard let desktop_user = session[kCGSessionUserNameKey] as? String else {
    stop("macOS did not report which account owns this desktop.")
}

if desktop_user != "tests" {
    stop("UI tests must use the tests desktop. This desktop belongs to \(desktop_user).")
}

guard let desktop_is_on_console = session[kCGSessionOnConsoleKey] as? Bool else {
    stop("macOS did not report whether the tests desktop is visible.")
}

if desktop_is_on_console {
    stop("The tests desktop is visible. Switch back to your own desktop before running UI tests.")
}
