import Testing
@testable import MootInstallerCore

#if os(macOS)
@Suite("Restart both launch agents")
struct LaunchAgentRestartEachTests {
    private let installed = LaunchAgent.Status.installed(plistPath: "/test/daemon.plist", dashboardURL: "http://localhost:4200")

    private func exercise(daemon: Bool?, manager: Bool?) -> (LaunchAgent.Status, [String]) {
        var calls: [String] = []
        let daemonRestart: (() -> (ok: Bool, detail: String))? = daemon.map { ok in
            { calls.append("daemon"); return (ok, ok ? "" : "d") }
        }
        let managerRestart: (() -> (ok: Bool, detail: String))? = manager.map { ok in
            { calls.append("manager"); return (ok, ok ? "" : "m") }
        }
        let result = LaunchAgent.restartEach(daemon: daemonRestart, manager: managerRestart, installed: installed)
        return (result, calls)
    }

    @Test func bothSucceed() {
        let (result, calls) = exercise(daemon: true, manager: true)
        #expect(result == installed)
        #expect(calls == ["daemon", "manager"])
    }
    @Test func daemonFailureStillRestartsManager() {
        let (result, calls) = exercise(daemon: false, manager: true)
        #expect(result == .launchctlFailed("daemon: d"))
        #expect(calls == ["daemon", "manager"])
    }
    @Test func managerFailureIsReported() {
        let (result, calls) = exercise(daemon: true, manager: false)
        #expect(result == .launchctlFailed("moot-mgr: m"))
        #expect(calls == ["daemon", "manager"])
    }
    @Test func bothFailuresAreReportedInOrder() {
        let (result, calls) = exercise(daemon: false, manager: false)
        #expect(result == .launchctlFailed("daemon: d; moot-mgr: m"))
        #expect(calls == ["daemon", "manager"])
    }
    @Test func absentDaemonStillRestartsManager() {
        let (result, calls) = exercise(daemon: nil, manager: true)
        #expect(result == installed)
        #expect(calls == ["manager"])
    }
    @Test func bothAbsentAreSkipped() {
        let (result, calls) = exercise(daemon: nil, manager: nil)
        #expect(result == installed)
        #expect(calls.isEmpty)
    }
}
#endif
