import Testing
@testable import MootManager

@Suite struct DaemonServiceStatusPrintTests {
    @Test func ignoresNestedStateAndPid() {
        let text = "service = {\n\t\tstate = active\n\t\tpid = 99\n\tstate = running\n\tpid = 4242\n}"
        #expect(DaemonServiceStatus.parse(printOutput: text) == DaemonServiceStatus(loaded: true, running: true, pid: 4242))
    }
    @Test func notRunning() {
        #expect(DaemonServiceStatus.parse(printOutput: "\tstate = not running\n") == DaemonServiceStatus(loaded: true, running: false, pid: nil))
    }
    @Test func runningWithoutPid() {
        #expect(DaemonServiceStatus.parse(printOutput: "\tstate = running\n") == DaemonServiceStatus(loaded: true, running: true, pid: nil))
    }
    @Test(arguments: ["abc", "0", "2147483648", "-1", "42x"])
    func invalidPid(_ pid: String) {
        #expect(DaemonServiceStatus.parse(printOutput: "\tstate = running\n\tpid = \(pid)\n") == nil)
    }
    @Test func noTopLevelState() {
        #expect(DaemonServiceStatus.parse(printOutput: "\t\tstate = active\n\tpid = 4242\n") == nil)
    }
    @Test func firstTopLevelStateWins() {
        #expect(DaemonServiceStatus.parse(printOutput: "\tstate = not running\n\tstate = running\n") == DaemonServiceStatus(loaded: true, running: false, pid: nil))
    }
}
