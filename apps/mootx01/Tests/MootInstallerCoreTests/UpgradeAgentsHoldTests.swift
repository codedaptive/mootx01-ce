import Foundation
import Testing
@testable import MootInstallerCore

private final class HoldEvents: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [String] = []
    func add(_ value: String) { lock.withLock { values.append(value) } }
    var all: [String] { lock.withLock { values } }
}

@Suite("Upgrade agent hold")
struct UpgradeAgentsHoldTests {
    private enum ChildFailure: Error, Equatable { case signal(Int) }

    @Test func successRestartsAfterBody() async throws {
        let events = HoldEvents()
        let hold = UpgradeAgentsHold(stopDaemon: { events.add("daemon"); return true },
            stopManager: { events.add("manager"); return true }, restart: { events.add("restart") })
        let result = try await hold.around(emit: { events.add($0) }) { events.add("body"); return 42 }
        #expect(result == 42)
        #expect(events.all == ["Stopping background services before placing binaries…", "daemon",
            "  ✓ resident daemon stopped (\(MootPaths.daemonLabel))", "manager",
            "  ✓ management console stopped (\(MootPaths.launchAgentLabel))", "body", "restart"])
    }

    @Test func failingBodyRestartsAndRethrows() async {
        let events = HoldEvents()
        let hold = UpgradeAgentsHold(stopDaemon: { events.add("daemon"); return true },
            stopManager: { events.add("manager"); return true }, restart: { events.add("restart") })
        await #expect(throws: ChildFailure.signal(9)) {
            try await hold.around(emit: { _ in }) { events.add("body"); throw ChildFailure.signal(9) }
        }
        #expect(events.all == ["daemon", "manager", "body", "restart"])
    }

    @Test func stoppedJobsIncludingBundleRestartAfterBody() async throws {
        let events = HoldEvents()
        let hold = UpgradeAgentsHold(stopDaemon: { events.add("daemon"); return true },
            stopBundle: { events.add("bundle"); return true },
            stopManager: { events.add("manager"); return true },
            restartBundle: { events.add("restart bundle") }, restart: { events.add("restart") })
        try await hold.around(emit: { events.add($0) }) { events.add("body") }
        #expect(events.all == ["Stopping background services before placing binaries…", "daemon",
            "  ✓ resident daemon stopped (\(MootPaths.daemonLabel))", "bundle",
            "  ✓ daemon provider bundle stopped (\(DaemonBundle.launchAgentLabel))", "manager",
            "  ✓ management console stopped (\(MootPaths.launchAgentLabel))", "body", "restart bundle", "restart"])
    }

    @Test func throwingBodyRestartsStoppedBundleBeforeOtherAgents() async {
        let events = HoldEvents()
        let hold = UpgradeAgentsHold(stopDaemon: { events.add("daemon"); return true },
            stopBundle: { events.add("bundle"); return true }, stopManager: { events.add("manager"); return true },
            restartBundle: { events.add("restart bundle") }, restart: { events.add("restart") })
        await #expect(throws: ChildFailure.signal(9)) {
            try await hold.around(emit: { _ in }) { events.add("body"); throw ChildFailure.signal(9) }
        }
        #expect(events.all == ["daemon", "bundle", "manager", "body", "restart bundle", "restart"])
    }

    @Test(arguments: [(false, false, false), (false, true, false), (true, false, true)])
    func bundleRefusalsRestartOnlyStoppedBundle(daemonOK: Bool, bundleOK: Bool, managerOK: Bool) async {
        let events = HoldEvents()
        let hold = UpgradeAgentsHold(stopDaemon: { events.add("daemon"); return daemonOK },
            stopBundle: { events.add("bundle"); return bundleOK }, stopManager: { events.add("manager"); return managerOK },
            restartBundle: { events.add("restart bundle") }, restart: { events.add("restart") })
        let labels = (daemonOK ? [] : [MootPaths.daemonLabel]) + (bundleOK ? [] : [DaemonBundle.launchAgentLabel])
            + (managerOK ? [] : [MootPaths.launchAgentLabel])
        do {
            try await hold.around(emit: { events.add($0) }) { events.add("body") }
            Issue.record("expected a stop refusal")
        } catch let refusal as UpgradeAgentsHold.StopRefused {
            #expect(refusal.labels == labels)
        } catch { Issue.record("unexpected error: \(error)") }
        #expect(events.all == ["Stopping background services before placing binaries…", "daemon",
            daemonOK ? "  ✓ resident daemon stopped (\(MootPaths.daemonLabel))" : "  ✗ resident daemon would not stop (\(MootPaths.daemonLabel))",
            "bundle", bundleOK ? "  ✓ daemon provider bundle stopped (\(DaemonBundle.launchAgentLabel))" : "  ✗ daemon provider bundle would not stop (\(DaemonBundle.launchAgentLabel))",
            "manager", managerOK ? "  ✓ management console stopped (\(MootPaths.launchAgentLabel))" : "  ✗ management console would not stop (\(MootPaths.launchAgentLabel))"]
            + (bundleOK ? ["restart bundle"] : []) + ["restart"])
    }

    @Test(arguments: [(false, true), (true, false), (false, false)])
    func refusedStopRestartsWithoutBody(daemonOK: Bool, managerOK: Bool) async {
        let events = HoldEvents()
        let hold = UpgradeAgentsHold(stopDaemon: { events.add("daemon"); return daemonOK },
            stopManager: { events.add("manager"); return managerOK }, restart: { events.add("restart") })
        let labels = (daemonOK ? [] : [MootPaths.daemonLabel]) + (managerOK ? [] : [MootPaths.launchAgentLabel])
        do {
            _ = try await hold.around(emit: { events.add($0) }) { events.add("body"); return 1 }
            Issue.record("expected a stop refusal")
        } catch let refusal as UpgradeAgentsHold.StopRefused {
            #expect(refusal.labels == labels)
            #expect(refusal.description == "the background services would not stop (\(labels.joined(separator: ", "))), so no binary was placed; they were restarted")
        } catch { Issue.record("unexpected error: \(error)") }
        #expect(events.all == ["Stopping background services before placing binaries…", "daemon",
            daemonOK ? "  ✓ resident daemon stopped (\(MootPaths.daemonLabel))" : "  ✗ resident daemon would not stop (\(MootPaths.daemonLabel))", "manager",
            managerOK ? "  ✓ management console stopped (\(MootPaths.launchAgentLabel))" : "  ✗ management console would not stop (\(MootPaths.launchAgentLabel))", "restart"])
    }
}
