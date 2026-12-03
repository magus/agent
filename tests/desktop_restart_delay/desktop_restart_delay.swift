@main
enum DesktopRestartDelayTests {
    static func main() {
        var retry = DesktopRestartDelay()

        for seconds in [2, 4, 8, 16, 32, 60, 60] {
            precondition(retry.next(after_running_for: nil) == .seconds(seconds))
        }

        precondition(retry.next(after_running_for: .seconds(1)) == .seconds(60))
        precondition(retry.next(after_running_for: .seconds(31)) == .seconds(2))
        precondition(retry.next(after_running_for: nil) == .seconds(4))
        print("Desktop restart delays passed")
    }
}
