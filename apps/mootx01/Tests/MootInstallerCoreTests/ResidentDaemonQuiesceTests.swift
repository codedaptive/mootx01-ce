// ResidentDaemonQuiesceTests.swift
//
// The upgrade-time quiesce helper, driven with a recording daemon control
// so every test can state exactly which daemon calls a step made. No
// launchctl is ever reached: the recorder IS the daemon.
//
// One behaviour's tests (the upgrade-time resident-daemon quiesce), kept together under the small-files test rule.

import EstateEncryption
import Foundation
import GeniusLocusKit
import Testing
@testable import MootInstallerCore

/// Records every daemon-control call in order.
private final class DaemonRecorder: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [String] = []
    private let running: Bool
    private let stopSucceeds: Bool

    init(running: Bool, stopSucceeds: Bool = true) {
        self.running = running
        self.stopSucceeds = stopSucceeds
    }

    var calls: [String] { lock.withLock { recorded } }

    private func record(_ call: String) { lock.withLock { recorded.append(call) } }

    var control: EstateEncryptionMigrator.DaemonControl {
        EstateEncryptionMigrator.DaemonControl(
            isRunning: { self.record("isRunning"); return self.running },
            stop: { self.record("stop"); return self.stopSucceeds },
            start: { self.record("start"); return true })
    }
}

private final class QuiesceLines: @unchecked Sendable {
    private let lock = NSLock()
    private var storage: [String] = []
    func append(_ line: String) { lock.withLock { storage.append(line) } }
    var lines: [String] { lock.withLock { storage } }
}

@Suite("ResidentDaemonQuiesce")
struct ResidentDaemonQuiesceTests {
    @Test(arguments: [false, true])
    func upgradeHoldIsReportedInUnservedBranches(useHold: Bool) async {
        let lines = QuiesceLines()
        let daemon = DaemonRecorder(running: true)
        let result = await ResidentDaemonQuiesce.$emit.withValue({ lines.append($0) }) {
            await ResidentDaemonQuiesce.$agentsHeldByUpgrade.withValue(true) {
                if useHold {
                    return await ResidentDaemonQuiesce.hold(residentServes: false, finding: .notLive(pid: 57574), daemon: daemon.control) { 7 }
                }
                return await ResidentDaemonQuiesce.run(residentServes: false, finding: .notLive(pid: 57574), step: "test", daemon: daemon.control) { 7 }
            }
        }
        #expect(result == 7)
        #expect(daemon.calls.isEmpty)
        #expect(lines.lines == ["  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes"])
    }
    @Test(arguments: [false, true])
    func unservedRunReportsFinding(useFinding: Bool) async {
        let lines = QuiesceLines()
        let daemon = DaemonRecorder(running: true)
        let result = await ResidentDaemonQuiesce.$emit.withValue({ lines.append($0) }) {
            await ResidentDaemonQuiesce.run(residentServes: false,
                finding: useFinding ? .notLive(pid: 57574) : nil, step: "test", daemon: daemon.control) { 7 }
        }
        #expect(result == 7)
        #expect(daemon.calls.isEmpty)
        #expect(lines.lines == [useFinding
            ? "  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; no resident serves this estate, so the daemon was not stopped"
            : "  resident check: no live resident serves this estate, so the daemon was not stopped"])
    }

    @Test(arguments: [false, true])
    func unservedHoldReportsFinding(useFinding: Bool) async {
        let lines = QuiesceLines()
        let daemon = DaemonRecorder(running: true)
        let result = await ResidentDaemonQuiesce.$emit.withValue({ lines.append($0) }) {
            await ResidentDaemonQuiesce.hold(residentServes: false,
                finding: useFinding ? .notLive(pid: 57574) : nil, daemon: daemon.control) { 7 }
        }
        #expect(result == 7)
        #expect(daemon.calls.isEmpty)
        #expect(lines.lines == [useFinding
            ? "  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; no resident serves this estate, so the daemon was not stopped"
            : "  resident check: no live resident serves this estate, so the daemon was not stopped"])
    }


    /// The one input the helper takes: whether a live resident serves the
    /// estate the step will open. Production derives it from the estate's own
    /// PID marker (`residentServes(pidURL:)`); these tests inject it.

    @Test("an estate no resident serves runs the work and never touches the daemon")
    func unservedEstateNeverTouchesTheDaemon() async {
        let daemon = DaemonRecorder(running: true)
        var ran = false
        let result = await ResidentDaemonQuiesce.run(
            residentServes: false,
            step: "kg_facts identity backfill", daemon: daemon.control
        ) { ran = true; return true }
        #expect(result == true)
        #expect(ran)
        #expect(daemon.calls.isEmpty)
    }

    @Test("a served estate stops a running daemon and restarts it after the work")
    func servedEstateStopsThenRestarts() async {
        let daemon = DaemonRecorder(running: true)
        var order: [String] = []
        let result = await ResidentDaemonQuiesce.run(
            residentServes: true,
            step: "daemon stop restart test", daemon: daemon.control
        ) { order.append("work"); return true }
        #expect(result == true)
        #expect(order == ["work"])
        #expect(daemon.calls == ["isRunning", "stop", "start"])
    }

    @Test("a failed step still restarts the daemon")
    func failedWorkStillRestarts() async {
        let daemon = DaemonRecorder(running: true)
        let result = await ResidentDaemonQuiesce.run(
            residentServes: true,
            step: "shared-content reclaim", daemon: daemon.control
        ) { false }
        #expect(result == false)
        #expect(daemon.calls == ["isRunning", "stop", "start"])
    }

    @Test("a served estate with no daemon running neither stops nor starts one")
    func servedEstateWithDaemonDownNeverStartsOne() async {
        let daemon = DaemonRecorder(running: false)
        let result = await ResidentDaemonQuiesce.run(
            residentServes: true,
            step: "distilled representation convergence", daemon: daemon.control
        ) { true }
        #expect(result == true)
        #expect(daemon.calls == ["isRunning"])
    }

    @Test("a daemon that will not stop fails the step without running it and reports nil")
    func daemonThatWillNotStopSkipsTheWork() async throws {
        let daemon = DaemonRecorder(running: true, stopSucceeds: false)
        var ran = false
        let lines = QuiesceLines()
        let result: Bool? = await ResidentDaemonQuiesce.$emit.withValue({ lines.append($0) }) {
            await ResidentDaemonQuiesce.run(
                residentServes: true,
                step: "kg_facts identity backfill", daemon: daemon.control
            ) { ran = true; return true }
        }
        #expect(result == nil)
        #expect(!ran)
        #expect(daemon.calls == ["isRunning", "stop"])
        // Byte-identical to the Rust port's `with_resident_serving` line.
        #expect(lines.lines == [
            "  ✗ kg_facts identity backfill failed — the resident daemon would not stop, so the step did not run"])
    }

    @Test("a hold stops the daemon once around many steps and restarts it once after the last")
    func holdQuiescesOnceAroundTheSequence() async {
        let daemon = DaemonRecorder(running: true)
        var steps: [String] = []
        let result = await ResidentDaemonQuiesce.hold(residentServes: true, daemon: daemon.control) {
            for step in ["schema", "kg_facts", "span encode"] {
                _ = await ResidentDaemonQuiesce.run(residentServes: true, step: step, daemon: daemon.control) {
                    steps.append(step); return true
                }
            }
            return steps.count
        }
        #expect(result == 3)
        #expect(steps == ["schema", "kg_facts", "span encode"])
        #expect(daemon.calls == ["isRunning", "stop", "start"])
    }

    @Test("a hold whose daemon will not stop runs nothing and reports nil")
    func holdThatCannotStopRunsNothing() async throws {
        let daemon = DaemonRecorder(running: true, stopSucceeds: false)
        var ran = false
        let lines = QuiesceLines()
        let result: Bool? = await ResidentDaemonQuiesce.$emit.withValue({ lines.append($0) }) {
            await ResidentDaemonQuiesce.hold(residentServes: true, daemon: daemon.control) {
                ran = true; return true
            }
        }
        #expect(result == nil)
        #expect(!ran)
        #expect(daemon.calls == ["isRunning", "stop"])
        // Byte-identical to the Rust port's `hold_resident_serving` line.
        #expect(lines.lines == [
            "  ✗ estate migration failed — the resident daemon would not stop, so no step ran"])
    }

    /// `EstateRecord.pidURL` returns the PID file inside the estate directory
    /// (not at the catalog root). StatusCommand uses this to find the correct
    /// PID file regardless of which estate is active.
    @Test("estate record's pidURL is estate.pid inside the estate directory, not at the catalog root")
    func pidURLIsInsideEstateDirectory() {
        let estateDir = URL(fileURLWithPath: "/tmp/test-estate", isDirectory: true)
        let record = EstateRecord(
            name: "default",
            directory: estateDir,
            kind: .registered,
            backend: .sqlite
        )
        #expect(record.pidURL == estateDir.appendingPathComponent("estate.pid"))
        #expect(!record.pidURL.path.contains("mootx01.pid"),
                "pidURL must not use the legacy catalog-root path")
    }
}
