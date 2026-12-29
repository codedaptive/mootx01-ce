// DreamCommand+DreamPass.swift
//
// DreamCommand.runDreamPass: one dream pass on an open estate, in the spec's
// order (GENIUSLOCUSKIT_SPEC § DUTY_LIFECYCLE; NEURONKIT_SPEC § 12.6): the due
// REM cycles, then the model batches, then the Class B duties, span encode last.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import NeuronKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import MootInstallerCore
import MootEstateOpen
import FactExtractionKit
import MootFactExtractorActivation
import MootProductIdentity
import Darwin

extension DreamCommand {
    /// Runs one dream pass on the open estate `handle`: the due REM cycles (`runRemCycles`), then the
    /// model batches (`payModelBatches`), then one batch of each Class B duty with span encode last
    /// (`payDreamDuties`). An empty or unmountable dreaming queue skips REM-ALPHA only; every later
    /// step still runs. A refused duty stamp passes up as `DreamDutyRefusal`; an estate that closes
    /// under a step logs the closed-estate line and ends the pass with `ExitCode.failure`. The
    /// builders install their child into `mootai`. Every line the pass writes itself goes to `log`.
    static func runDreamPass(
        kit: GeniusLocusKit, handle: EstateHandle, estateName: String,
        settingsDirectory: URL, executableURL: URL, now: Date, sessionID: String,
        mootai: ProcessModelRuntime.MootAIChildSlot = ProcessModelRuntime.mootaiChild,
        log: @escaping @Sendable (String) -> Void = { Logging.stderr.log($0) }
    ) async throws {
        // Force-mount the dreaming queue so that `dreamingQueuePendingCount`
        // returns a real count from the persistent queue.sqlite rather than nil
        // (nil = "not mounted in this session", not "definitely empty"). This is
        // the correct path after a process restart: prior recall events populated
        // queue.sqlite, but the in-memory queue registry starts empty.
        await kit.mountDreamingQueue(for: handle)

        // On-mount crash recovery: reclaim any stale "dreaming" cur jobs left by
        // a prior dream process that died mid-cycle before replying Done. The
        // caller holds the dreaming lease (its tryAcquire succeeded), which
        // guarantees the prior holder is dead, so every "dreaming" cur row is an
        // orphan. Resetting them to "new" means REM-ALPHA re-processes them.
        await kit.reclaimStaleDreamingJobs(for: handle)

        // §12.2 REM-ALPHA gate: ALPHA runs only when the dreaming queue holds jobs.
        // nil → the queue could not be mounted (no qualifying recall yet);
        // 0   → mounted and empty. Either way only ALPHA is skipped: THETA, BETA
        // and OMEGA keep their own cadence gates, and the batches still run.
        let pending = await kit.dreamingQueuePendingCount(for: handle)
        switch pending {
        case nil:
            log("mootx01 dream: dreaming queue not mountable for estate '\(estateName)' — REM-ALPHA skipped")
        case 0?:
            log("mootx01 dream: dreaming queue is empty for estate '\(estateName)' — REM-ALPHA skipped")
        case let count?:
            log("mootx01 dream: \(count) dreaming job(s) pending for estate '\(estateName)' — running REM-ALPHA cycle")
        }
        let alphaPending = (pending ?? 0) > 0

        try await Self.runRemCycles(kit: kit, handle: handle, estateName: estateName,
            alphaPending: alphaPending, now: now, sessionID: sessionID, log: log)
        try await Self.payModelBatches(kit: kit, handle: handle, settingsDirectory: settingsDirectory,
            executableURL: executableURL, now: now, mootai: mootai, log: log)
        try await Self.payDreamDuties(kit: kit, handle: handle, now: now, log: log)
    }
}

#endif
