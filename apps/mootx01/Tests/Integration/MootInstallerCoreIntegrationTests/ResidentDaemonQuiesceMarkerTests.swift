import Foundation
import Testing
@testable import MootInstallerCore

private extension Process {
    func waitForExitByPollingIsRunning() {
        while isRunning { usleep(10_000) }
    }
}

@Suite("Resident marker quiescence")
struct ResidentDaemonQuiesceMarkerTests {
    @Test("the PID marker decides: absent, dead or our own pid means no resident")
    func pidMarkerDecidesResidency() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("quiesce-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let pidURL = dir.appendingPathComponent("estate.pid")
        #expect(!ResidentDaemonQuiesce.residentServes(pidURL: pidURL))            // absent
        try "999999".write(to: pidURL, atomically: true, encoding: .utf8)
        #expect(!ResidentDaemonQuiesce.residentServes(pidURL: pidURL))            // dead
        try String(ProcessInfo.processInfo.processIdentifier).write(to: pidURL, atomically: true, encoding: .utf8)
        #expect(!ResidentDaemonQuiesce.residentServes(pidURL: pidURL))            // ourselves
        try "not a pid".write(to: pidURL, atomically: true, encoding: .utf8)
        #expect(!ResidentDaemonQuiesce.residentServes(pidURL: pidURL))            // garbage
    }

    /// A live process whose executable is NOT a mootx01 binary must be rejected
    /// by the identity gate even though `kill(pid, 0)` succeeds. Proves that
    /// `ProcessIdentity.isLiveProcess` uses `proc_pidpath` on macOS (or
    /// `/proc/<pid>/comm` on Linux) and not bare existence alone.
    ///
    /// Mutation proof: replacing `name.hasPrefix(expectedPrefix)` with `true` in
    /// `ProcessIdentity.isLiveProcess` would make this test fail, because the
    /// sleep(1) child is live and signallable.
    @Test("a live non-mootx01 process does not pass the resident identity gate")
    func liveNonMootx01ProcessIsNotServed() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("quiesce-foreign-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let pidURL = dir.appendingPathComponent("estate.pid")
        // Spawn a child process whose executable name does not start with
        // "mootx01" — sleep(1) lives at /bin/sleep.
        let child = Process()
        child.executableURL = URL(fileURLWithPath: "/bin/sleep")
        child.arguments = ["30"]
        try child.run()
        defer {
            child.terminate()
            child.waitForExitByPollingIsRunning()
        }
        // Write a full marker (pid, the child's real start token, a port) so the
        // absent, no-token, dead-pid and token checks all pass and only the
        // executable-name gate can refuse it.
        let token = try #require(ProcessIdentity.startToken(of: child.processIdentifier))
        try ResidentMarker(pid: child.processIdentifier, startToken: token, port: 4242).write(to: pidURL)
        // The identity gate must reject the non-mootx01 binary even though the
        // process is live and signallable.
        let result = ResidentDaemonQuiesce.residentServes(pidURL: pidURL)
        #expect(!result,
            "live sleep(1) process must not pass the mootx01 identity gate")
    }

}
