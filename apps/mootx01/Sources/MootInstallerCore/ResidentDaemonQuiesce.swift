// ResidentDaemonQuiesce.swift
//
// The one place `mootx01 upgrade` stops and restarts the resident daemon
// around an estate migration step. Every step routes through `run`, so the
// rule "quiesce only when the estate being upgraded is the resident one"
// is decided once, and the stop → work → restart shape cannot drift
// between steps. When no resident serves the estate, the line printed says
// why, from the estate's `ResidentFinding`.

import EstateEncryption
import Foundation

public enum ResidentDaemonQuiesce {
    /// The daemon is already held down by an enclosing `hold`; every step
    /// `run` inside it runs its work without stopping or starting anything.
    /// Task-local so the hold follows the sequence it wraps and nothing else.
    @TaskLocal static var heldByEnclosingHold = false

    /// Where every line this helper prints goes; tests bind it to capture them.
    @TaskLocal static var emit: @Sendable (String) -> Void = { print($0) }

    /// True inside a convergence the parent `mootx01 upgrade` runs while its
    /// `UpgradeAgentsHold` has the daemon stopped; the not-serving line then
    /// says the upgrade stopped it. Public: the mootx01 target binds it.
    @TaskLocal public static var agentsHeldByUpgrade: Bool = false

    /// Quiesce the resident daemon ONCE around a whole sequence of steps.
    /// Every step still calls `run`; inside the hold it finds the daemon
    /// already stopped and just does its work. One stop and one start per
    /// upgrade: each restart of the resident on an encrypted estate is a
    /// Keychain read, and the per-step quiesce cost the operator one prompt
    /// per migration step.
    public static func hold<T>(
        estatePIDURL: URL,
        daemon: EstateEncryptionMigrator.DaemonControl,
        sequence: () async -> T
    ) async -> T? {
        let finding = ResidentFinding.read(pidURL: estatePIDURL)
        return await hold(residentServes: finding.servesEstate, finding: finding, daemon: daemon, sequence: sequence)
    }

    /// The decision already made; tests inject it. `finding` explains a
    /// not-serving decision in the line printed (`ResidentFinding.notServingLine`).
    /// Returns nil only when the daemon would not stop, in which case nothing
    /// in the sequence runs and the failure line below is printed; every
    /// caller fails its run on nil. The would-not-stop line is byte-identical
    /// to the Rust port's `hold_resident_serving`; the not-serving line is not:
    /// the Rust port prints one general line with no finding.
    public static func hold<T>(
        residentServes: Bool,
        finding: ResidentFinding? = nil,
        daemon: EstateEncryptionMigrator.DaemonControl,
        sequence: () async -> T
    ) async -> T? {
        guard residentServes else {
            emit(ResidentFinding.notServingLine(finding, heldByUpgrade: agentsHeldByUpgrade))
            return await $heldByEnclosingHold.withValue(true) { await sequence() }
        }
        let wasRunning = daemon.isRunning()
        if wasRunning && !daemon.stop() {
            emit("  ✗ estate migration failed — the resident daemon would not stop, so no step ran")
            return nil
        }
        let result = await $heldByEnclosingHold.withValue(true) { await sequence() }
        if wasRunning {
            _ = daemon.start()
        }
        return result
    }

    /// Quiesce the resident daemon around `work` when the estate's own PID
    /// marker names a live mootx01 process: that is the one fact that says a
    /// resident serves THIS estate. No marker, or a dead one, and the daemon is
    /// left running because it is serving some other estate or nothing.
    public static func run<T>(
        estatePIDURL: URL,
        step: String,
        daemon: EstateEncryptionMigrator.DaemonControl,
        work: () async -> T
    ) async -> T? {
        let finding = ResidentFinding.read(pidURL: estatePIDURL)
        return await run(residentServes: finding.servesEstate, finding: finding, step: step, daemon: daemon, work: work)
    }

    /// The decision already made: `residentServes` says whether a live resident
    /// serves the estate the step will open, and `finding` explains a
    /// not-serving decision in the line printed. Tests inject both.
    /// Returns nil only when the daemon would not stop: `work` does not run
    /// and the `<step> failed` line below is printed, byte-identical to the
    /// Rust port's `with_resident_serving`; every caller fails on nil. The
    /// not-serving line is not byte-identical: the Rust port prints one
    /// general line with no finding.
    public static func run<T>(
        residentServes: Bool,
        finding: ResidentFinding? = nil,
        step: String,
        daemon: EstateEncryptionMigrator.DaemonControl,
        work: () async -> T
    ) async -> T? {
        if heldByEnclosingHold {
            return await work()
        }
        guard residentServes else {
            emit(ResidentFinding.notServingLine(finding, heldByUpgrade: agentsHeldByUpgrade))
            return await work()
        }
        let wasRunning = daemon.isRunning()
        if wasRunning && !daemon.stop() {
            emit("  ✗ \(step) failed — the resident daemon would not stop, so the step did not run")
            return nil
        }
        let result = await work()
        if wasRunning {
            _ = daemon.start()
        }
        return result
    }

    /// True when the marker at `pidURL` names a live resident other than this
    /// process (`ResidentFinding.read` is `.live`: a live mootx01 process with
    /// the marker's pid and start token). Same check `serve` makes before
    /// forwarding.
    public static func residentServes(pidURL: URL) -> Bool {
        ResidentFinding.read(pidURL: pidURL).servesEstate
    }
}
