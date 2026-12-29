import Testing
@testable import MootManager
@testable import MootManagerTestSupport

@Suite struct DaemonServiceManagerTests {
    private let target = DaemonServiceTarget(uid: 501, label: "test.service.label", homePath: "/Users/someone")

    @Test(arguments: [
        (LaunchctlOutcome.exited(status: 0, output: "\tstate = running\n\tpid = 4242\n"), Result<DaemonServiceStatus, DaemonServiceFailure>.success(DaemonServiceStatus(loaded: true, running: true, pid: 4242))),
        (.exited(status: 113, output: ""), .success(DaemonServiceStatus(loaded: false, running: false, pid: nil))),
        (.exited(status: 5, output: ""), .failure(.launchctlFailed)),
        (.exited(status: 0, output: "unparseable"), .failure(.launchctlUnreadable)),
        (.timedOut, .failure(.launchctlTimeout)),
        (.outputTooLarge, .failure(.launchctlUnreadable)),
        (.launchFailed, .failure(.launchctlFailed))
    ])
    func stateMapsPrint(_ outcome: LaunchctlOutcome, _ expected: Result<DaemonServiceStatus, DaemonServiceFailure>) async {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: outcome)
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        #expect(await manager.state() == expected)
        #expect(await stub.recorded() == [["print", "gui/501/test.service.label"]])
    }

    @Test(arguments: [
        (LaunchctlOutcome.exited(status: 0, output: "\tstate = running\n"), false, LaunchctlOutcome.exited(status: 0, output: ""), LaunchctlOutcome.exited(status: 0, output: ""), DaemonServiceFailure?.none, [["print", "gui/501/test.service.label"]]),
        (.exited(status: 0, output: "\tstate = not running\n"), false, .exited(status: 0, output: ""), .exited(status: 0, output: ""), nil, [["print", "gui/501/test.service.label"], ["kickstart", "gui/501/test.service.label"]]),
        (.exited(status: 113, output: ""), false, .exited(status: 0, output: ""), .exited(status: 0, output: ""), .notInstalled, [["print", "gui/501/test.service.label"]]),
        (.exited(status: 113, output: ""), true, .exited(status: 0, output: ""), .exited(status: 0, output: ""), nil, [["print", "gui/501/test.service.label"], ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"], ["kickstart", "gui/501/test.service.label"]]),
        (.exited(status: 113, output: ""), true, .exited(status: 5, output: ""), .exited(status: 0, output: ""), .launchctlFailed, [["print", "gui/501/test.service.label"], ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"]]),
        (.exited(status: 0, output: "\tstate = not running\n"), false, .exited(status: 0, output: ""), .exited(status: 5, output: ""), .launchctlFailed, [["print", "gui/501/test.service.label"], ["kickstart", "gui/501/test.service.label"]]),
        (.exited(status: 5, output: ""), true, .exited(status: 0, output: ""), .exited(status: 0, output: ""), .launchctlFailed, [["print", "gui/501/test.service.label"]])
    ])
    func startSequences(_ printed: LaunchctlOutcome, _ exists: Bool, _ bootstrap: LaunchctlOutcome, _ kickstart: LaunchctlOutcome, _ expected: DaemonServiceFailure?, _ calls: [[String]]) async {
        let stub = StubLaunchctl()
        await stub.set("print", outcome: printed)
        await stub.set("bootstrap", outcome: bootstrap)
        await stub.set("kickstart", outcome: kickstart)
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { path in exists && path == "/Users/someone/Library/LaunchAgents/test.service.label.plist" })
        #expect(await manager.start() == expected)
        #expect(await stub.recorded() == calls)
    }

    @Test(arguments: [(Int32(0), DaemonServiceFailure?.none), (3, nil), (113, nil), (5, .launchctlFailed)])
    func stopExitStatus(_ status: Int32, _ expected: DaemonServiceFailure?) async {
        let stub = StubLaunchctl()
        await stub.set("bootout", outcome: .exited(status: status, output: ""))
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        #expect(await manager.stop() == expected)
        #expect(await stub.recorded() == [["bootout", "gui/501/test.service.label"]])
    }

    @Test(arguments: [(LaunchctlOutcome.timedOut, DaemonServiceFailure.launchctlTimeout), (.outputTooLarge, .launchctlUnreadable), (.launchFailed, .launchctlFailed)])
    func stopProcessFailures(_ outcome: LaunchctlOutcome, _ expected: DaemonServiceFailure) async {
        let stub = StubLaunchctl()
        await stub.set("bootout", outcome: outcome)
        let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in false })
        #expect(await manager.stop() == expected)
        #expect(await stub.recorded() == [["bootout", "gui/501/test.service.label"]])
    }

    @Test(arguments: [(LaunchctlOutcome.timedOut, DaemonServiceFailure.launchctlTimeout), (.outputTooLarge, .launchctlUnreadable), (.launchFailed, .launchctlFailed)])
    func startStopsOnProcessFailureAtEachStage(_ outcome: LaunchctlOutcome, _ expected: DaemonServiceFailure) async {
        for verb in ["print", "bootstrap", "kickstart"] {
            let stub = StubLaunchctl()
            await stub.set("print", outcome: .exited(status: 113, output: ""))
            await stub.set(verb, outcome: outcome)
            let manager = DaemonServiceManager(launchctl: stub, target: target, fileExists: { _ in true })
            #expect(await manager.start() == expected)
            let calls: [[String]]
            switch verb {
            case "print": calls = [["print", "gui/501/test.service.label"]]
            case "bootstrap": calls = [["print", "gui/501/test.service.label"], ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"]]
            default: calls = [["print", "gui/501/test.service.label"], ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"], ["kickstart", "gui/501/test.service.label"]]
            }
            #expect(await stub.recorded() == calls)
        }
    }
}
