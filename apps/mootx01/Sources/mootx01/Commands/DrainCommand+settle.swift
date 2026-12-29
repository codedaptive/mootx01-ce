#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import FactExtractionKit
import MootFactExtractorActivation
import Darwin

extension DrainCommand {
    static func settle(
        kit: GeniusLocusKit, handle: EstateHandle, storage: SQLiteStorage,
        newDatabase: NewEstateDatabase?, estate: EstateRecord,
        encryption: EstateManifest.Encryption, declaration: EstateManifest.Encryption?,
        now: Date, clock: @escaping @Sendable () -> Date = { Date() },
        refreshManifest: (EstateRecord, EstateManifest.Encryption, EstateManifest.Encryption?, Date) throws -> Bool = Self.refreshManifest
    ) async throws {
        let estateName = estate.name
        do {
            if let newDatabase {
                try await kit.provisionDefaultEncoderIfAbsent(for: handle)
                _ = try await GLKMigrationCatalog.createCurrentLayout(
                    kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            } else {
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
            }
            if try refreshManifest(estate, encryption, declaration, now) {
                Logging.stderr.log("mootx01 drain: estate manifest refreshed (format \(EstateFormatVersion.current), schema \(GeniusLocusKitSchema.version))")
            }
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        } catch let mismatch as EstateOpenPosture.PostureMismatch {
            Logging.stderr.log(RequestedPosture.refusalLine(command: "drain", mismatch))
            throw ExitCode.failure
        } catch {
            Logging.stderr.log("mootx01 drain fatal: estate migration/wiring failed: \(error)")
            throw ExitCode.failure
        }

        // The finisher pays every row-debt duty to settlement, so it activates
        // what the resident and the coordinator activate: the batch limits,
        // recall compression, the lattice scorer, the estate's selected fact
        // extractor, and the subject rider. A provider that cannot be
        // activated leaves its lane owed and says so.
        let factSettingsDirectory = estate.kind == .registered
            ? EstateCatalog.configurationDirectory : estate.directory
        try await PreferredWorkerBuilder.configure(kit: kit, handle: handle, settingsDirectory: factSettingsDirectory)
        await kit.configureDutyLimits(
            DutyLimits(settings: MootProductIdentity.Settings.load(configurationDirectory: factSettingsDirectory)),
            for: handle)
        // The lattice scorer, NuExtract fact extraction and recall
        // compression's fp16 export install the process's `mootai` child from
        // the `mootai` beside this executable, and NuExtract is looked for in
        // its install directory's share; the Apple extractor and recall
        // compression's w8a16 export run in process. With no executable
        // resolved, or no `mootai` beside it, no lattice scorer is built and
        // one line names only what stays off and owed: the lattice-score lane,
        // the fact-extraction lane unless Apple is selected, and recall
        // compression unless the in-process export activated.
        try await activateModelLanes(kit: kit, handle: handle, settingsDirectory: factSettingsDirectory,
                                     executableURL: ServeCommand.resolvedCurrentExecutableURL(),
                                     log: { Logging.stderr.log($0) })
        if ToolProjection.subjectRiderEnabled {
            do {
                try await kit.enableAppleSubjectRider(for: handle)
            } catch {
                let outcome = DrainSubjectRiderLine.line(error: error)
                Logging.stderr.log(outcome.text)
                if outcome.estateClosed { return }
            }
        }

        // Poll the drain status (the same surface as `moot_drain_status`) until
        // the ENCODE drain is idle — the queue is empty whether this process
        // drained it (held the lease) or a resident did. The sweep's drain
        // wait and this poll are each capped by `DrainOwedSweep.encodeWaitCap`
        // so neither can hang forever; the duty settle loop below has no such
        // cap.
        //
        // Keyed on the encode drain only via `DrainStatus.encodeSettled`:
        // the "distillation" entry can only
        // settle via a `moot_distill` sweep or the hourly standing signal —
        // neither of which this command runs — so polling ALL drains would
        // spin to the cap holding the encode DrainLease and wedge the next
        // serve session's encode queue. This finisher's contract is the
        // encode queue and its lease; it exits as soon as that is settled.
        //
        // First, queue what no job covers: a drawer with neither index state
        // nor an encode job (an import killed before its enqueue, a claimant
        // that died) is owed work the queue depth does not show. The status
        // counts it as pending (`encodeUnqueuedOwed`), but only a sweep queues
        // it, so the finisher runs the sweep (DrainOwedSweep) when that count
        // is non-zero. The sweep never retrains; the retrain duty below pays
        // that. A sweep that fails, its drain-wait budget spent included,
        // prints a warning and the poll still runs, unless the estate closed
        // (below).
        //
        // An estate that closed under the finisher (GLK B-2: a GLK call
        // throws `estateNotOpen`) cannot settle, so each step that meets it
        // (the subject rider above, the steps below) prints the closed-estate line (ClosedEstateLine) and the
        // finisher skips its remaining estate steps. A status poll that
        // throws anything else counts as no drains reported, which reads as
        // settled.
        if await DrainOwedSweep.run(kit: kit, handle: handle, now: now, log: { Logging.stderr.log($0) }) {
            return
        }
        // A wall-clock cap on this wait, read from the system clock: it bounds
        // how long the finisher waits, it is not the command's instant. Each
        // status poll reads the estate at `now`, the drain's start instant.
        let deadline = Date().addingTimeInterval(TimeInterval(DrainOwedSweep.encodeWaitCap.components.seconds))
        while Date() < deadline {
            let drains: [DrainStatus]
            do {
                drains = try await kit.drainStatuses(handle, now: now)
            } catch {
                if let closed = ClosedEstateLine.line(command: "drain", step: "encode queue wait", error: error) {
                    Logging.stderr.log(closed)
                    return
                }
                drains = []
            }
            if DrainStatus.encodeSettled(drains) { break }
            try? await Task.sleep(for: .seconds(1))
        }
        Logging.stderr.log("mootx01 drain: encode queue settled for estate '\(estateName)'")
        // The basis retrain's heartbeat (a retrain-basis job the resident
        // queued may settle here): one stderr line per report, like the duty
        // lines below.
        await kit.setRebuildProgressObserver(handle) { progress in
            Logging.stderr.log(
                "mootx01 reindex: \(progress.phase.rawValue) \(progress.modelID) — \(progress.done)/\(progress.total)")
        }
        // A full container-centroid rebuild runs for minutes inside one span
        // batch: one line per 10,000 sources folded.
        await kit.setCentroidRebuildProgressObserver(handle) { progress in
            Logging.stderr.log("mootx01 drain: container centroids — \(progress.done)/\(progress.total) sources")
        }

        // Claimed ("cur") duty jobs whose claimer died sit in flight until
        // reclaimed. The reclaim resets them on every duty stream whose
        // `duty-claim-<duty>` lease no live process holds, so the settle
        // passes below pay them; a stream a live process (a resident serve)
        // holds keeps its claims. The first mount of the duty queue runs the
        // same reclaim, so the count is what is left after it.
        do {
            let reclaimed = try await kit.reclaimStaleDutyJobs(for: handle)
            if reclaimed > 0 { Logging.stderr.log("mootx01 drain: reclaimed \(reclaimed) orphaned duty job(s)") }
        } catch {
            if let closed = ClosedEstateLine.line(command: "drain", step: "duty reclaim", error: error) {
                Logging.stderr.log(closed)
                return
            }
            Logging.stderr.log("mootx01 drain warning: duty reclaim failed: \(error) — continuing")
        }

        for kind in DrainSettleOrder.kinds {
            let passNow = Date()
            do {
                _ = try await kit.payDutyUntilSettled(kind, in: handle, now: passNow, progress: { report in
                    Logging.stderr.log(
                        "mootx01 drain: \(kind.rawValue) — \(report.unitsPaid) paid, \(report.remainingDebt) remaining")
                }, clock: clock)
            } catch {
                if let closed = ClosedEstateLine.line(command: "drain", step: "\(kind.rawValue) settle", error: error) {
                    Logging.stderr.log(closed)
                    return
                }
                Logging.stderr.log("mootx01 drain warning: \(kind.rawValue) settle error: \(error) — continuing")
            }
        }

        do {
            guard try await kit.basisRetrainOwed(for: handle) else { return }
        } catch {
            Logging.stderr.log(ClosedEstateLine.line(command: "drain", step: "basis retrain", error: error)
                ?? "mootx01 drain warning: basis retrain error: \(error) — continuing")
            return
        }
        let retrainNow = clock()
        let queued: Result<Bool, any Error>
        do {
            queued = .success(try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: retrainNow))
        } catch {
            queued = .failure(error)
        }
        if let line = await BasisRetrainPayLine.line(queued: queued, pay: {
            try await kit.payDutyUntilSettled(.retrainBasis, in: handle, now: retrainNow)
        }) {
            Logging.stderr.log(line)
        }
    }
}

#endif
