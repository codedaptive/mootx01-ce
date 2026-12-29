#if GLK_MIGRATION_V1_0_TO_V1_1
// Over 150 lines: runSharedContentMigration(handle:admission:now:embeddingModels:) is one function; splitting its body would be a logic change.
// SharedContentMigration.swift
//
// The resumable, fail-dark legacy migration (GLK shared-content 1.1).
//
// Migrates a pre-cutover estate — one whose Corpus lane copied Drawer text
// into the legacy `chunks` table and keyed derived rows by chunk UUID —
// onto the shared-content layout in place:
//
//   discovered → canonicalValidated → legacyInventoryCaptured →
//   legacyDerivedCleared → legacySchemaRetired → drawerIndexRebuilt →
//   verified → reclaimPending → complete
//
// Every transition is idempotent and persisted in a migration record that
// is INDEPENDENT of the derived tables being replaced, so a crash or
// cancellation resumes from the last verified transition. The Corpus lane
// stays explicitly dark until `verified`; LocusKit recall is available
// throughout. Drawers, audit and lineage state, relationships, and
// unrelated/shared vector representations are never reconstructed or
// deleted — the protected-state baseline folds prove it at verification.
//
// DETECTION keys on schema declarations plus table/column layout probes —
// never on one magic version number: a legacy estate is one whose storage
// still carries the `chunks` copy lane. Fresh post-cutover estates never
// create it and bypass migration entirely.

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

let migrationLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "GeniusLocusKit")

// MARK: - Circuit-breaker constants

/// Number of consecutive identical failures required to park the migration.
/// Three is chosen as a practical trade-off — enough to absorb transient
/// storage hiccups (disk-full spike, momentary lock contention) without
/// letting a deterministic failure class spin forever at 100% CPU.
private let sharedContentCircuitBreakerThreshold = 3

/// Migration implementation version token. Update this constant when a code
/// change is expected to resolve a class of parked failures; a mismatch
/// between the stored token and this constant causes an auto-clear on the
/// next run, giving the updated code a fresh attempt without operator action.
///
/// **Bump this in the SAME commit as any change to migration behavior.** A
/// token that does not move with the code it describes silently withholds the
/// fix from exactly the estates the fix was written for.
let sharedContentMigrationVersion = "mxe-bb-4"

// MARK: - Runner

package extension GeniusLocusKit {

    /// Write the format stamp this step owns, 1.1, only when the stored stamp
    /// is present and below 1.1.
    ///
    /// This step is the chain's 1.0 -> 1.1 hop, and a hop writes only its own
    /// target and never lowers a stamp. An unstamped estate (nil) is either a
    /// new database or an initialized estate whose stamp is missing; this step
    /// writes nothing for either. A new database is stamped by provision or
    /// `createCurrentLayout`; an initialized one with no stamp is refused as
    /// migration required and never stamped here. A stamp at
    /// or past 1.1 belongs to a later hop or to provision. The read throws on a
    /// registered format table whose singleton row is missing, the same refusal
    /// the Rust port gives.
    private func stampHopTargetIfBelow(storage: any Storage, now: Date) async throws {
        let format = EstateFormatStore(storage: storage)
        guard let stored = try await format.readIfPresent(), stored < .v1_1 else { return }
        try await format.stamp(.v1_1, now: now)
    }

    @discardableResult
    func runSharedContentMigration(
        handle: EstateHandle, admission: SchemaUpgradeAdmission?, now: Date,
        embeddingModels: [EmbeddingModel] = CorpusEnsemble.defaultEnsemble()
    ) async throws -> SharedContentMigrationReport {
        _ = try requireSchemaUpgradeAdmission(admission)
        let storage: any Storage
        do { storage = try migrationStorage(for: handle) }
        catch {
            throw SharedContentMigrationError.storageFailure(
                state: .discovered, reason: "no storage registered for estate")
        }
        let source = try await LocusDrawerCorpusContentSource(kit: self, handle: handle)
        let wiredFingerprint = CorpusContentEngine.configurationFingerprint(
            mode: .attached, models: embeddingModels)
        try await migrateSchema(of: storage, to: SharedContentMigrationStore.schemaDeclaration, admission: admission)
        let store = SharedContentMigrationStore(storage: storage)

        var record: SharedContentMigrationRecord
        if let existing = try await store.load() {
            record = existing
        } else {
            if try await EstateFormatStore(storage: storage).readIfPresent() == .current {
                let complete = SharedContentMigrationRecord(
                    state: .complete,
                    detectedLayout: "current",
                    legacyChunkIDs: [], legacyVectorKeys: [],
                    protectedBaseline: [:],
                    rebuildCursor: nil, rebuiltContentCount: 0,
                    estimatedReclaimableBytes: nil, reclaimedBytes: nil,
                    legacyChunkCount: nil, legacyVectorKeyCount: nil,
                    ensembleFingerprint: wiredFingerprint,
                    providerGenerations: nil)
                return report(for: complete)
            }
            // 1. discovered — structural detection, never a version number.
            let layout = try await SharedContentMigrationDetection.detectLegacyLayout(storage: storage)
            let fresh = SharedContentMigrationRecord(
                state: .discovered,
                detectedLayout: layout ?? "fresh",
                legacyChunkIDs: [], legacyVectorKeys: [],
                protectedBaseline: [:],
                rebuildCursor: nil, rebuiltContentCount: 0,
                estimatedReclaimableBytes: nil, reclaimedBytes: nil,
                legacyChunkCount: nil, legacyVectorKeyCount: nil,
                ensembleFingerprint: nil, providerGenerations: nil)
            if layout == nil {
                // Fresh estate: no historical migration bookkeeping is
                // created. The format row moves only when it is stamped below
                // 1.1 (this hop's target); an unstamped estate stays unstamped
                // and an estate already at or past 1.1 keeps its stamp.
                try await stampHopTargetIfBelow(storage: storage, now: now)
                var complete = fresh
                complete.state = .complete
                complete.ensembleFingerprint = wiredFingerprint
                return report(for: complete)
            }
            record = fresh
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }
        // Circuit-breaker: refuse to run if parked under the current version.
        // If the migration implementation version has changed (a code update),
        // auto-clear the park and give the new code a fresh attempt.
        if let cb = record.circuitBreaker, let parkedAt = cb.parkedAt {
            if cb.parkedUnderMigrationVersion == sharedContentMigrationVersion {
                throw SharedContentMigrationError.migrationParked(
                    atState: cb.lastFailureState ?? record.state,
                    failureCount: cb.failureCount,
                    error: cb.lastFailureError ?? "(unknown)",
                    parkedAt: parkedAt)
            }
            // Version changed — auto-clear the park and continue.
            migrationLog.notice(
                "shared-content migration auto-clearing park (version changed from \(cb.parkedUnderMigrationVersion ?? "<none>", privacy: .public) to \(sharedContentMigrationVersion, privacy: .public))")
            record.circuitBreaker = nil
            try await store.save(record, now: now)
        }

        if record.state == .complete {
            if record.ensembleFingerprint == wiredFingerprint {
                try await stampHopTargetIfBelow(storage: storage, now: now)
                return report(for: record)
            }
            // Follow-on ENSEMBLE UPGRADE: the completed record's recorded
            // configuration differs from the wired one (new provider, new
            // version, new index layout). The structural rebuild is intact;
            // re-enter at the provider phases — train what is missing,
            // backfill only absent coverage, re-verify, and restamp the
            // fingerprint. Never trusted as complete until then.
            migrationLog.notice(
                "shared-content upgrade: recorded ensemble \(record.ensembleFingerprint ?? "<none>", privacy: .public) != wired \(wiredFingerprint, privacy: .public) — entering provider upgrade")
            record.state = .drawerIndexRebuilt
            try await store.save(record, now: now)
        }

        // Circuit-breaker wrapper: catch any failure from the state-machine steps,
        // track consecutive identical failures, and park when the threshold is reached.
        // Distinct errors or errors at different committed states reset the count so
        // that transient hiccups never park a healthy migration.
        do {

        // 2. canonicalValidated — every active legacy source resolves to a
        //    Drawer. Stop dark on orphans; never synthesize Drawers.
        if record.state.ordinal < SharedContentMigrationState.canonicalValidated.ordinal {
            let sourceIDs = try await legacySourceIDs(storage: storage)
            var orphans: [String] = []
            for id in sourceIDs {
                if try await source.record(for: id) == nil { orphans.append(id) }
            }
            if !orphans.isEmpty {
                migrationLog.error(
                    "shared-content migration: \(orphans.count, privacy: .public) orphaned legacy sources — lane stays dark")
                throw SharedContentMigrationError.orphanedLegacySources(
                    ids: orphans.sorted(), state: .canonicalValidated)
            }
            record.state = .canonicalValidated
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        if record.state.ordinal < SharedContentMigrationState.legacyInventoryCaptured.ordinal {
            let chunkIDs = try await legacyChunkIDs(storage: storage)
            record.legacyChunkIDs = chunkIDs
            record.legacyVectorKeys = try await legacyVectorKeys(
                storage: storage, chunkIDs: Set(chunkIDs))
            record.protectedBaseline = try await protectedBaseline(
                storage: storage, admission: admission, legacyVectorKeys: Set(record.legacyVectorKeys))
            record.state = .legacyInventoryCaptured
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        // Capacity refusal is deliberately BEFORE the first destructive
        // transition. A resumed estate already beyond this point must finish;
        // it may not strand itself because the host's current free RAM changed.
        if record.state == .legacyInventoryCaptured,
           embeddingModels.contains(where: \.isTrainable) {
            try SharedContentTrainingCapacity.require(
                contentCount: try await source.activeContentIDs().count)
        }

        if record.state.ordinal < SharedContentMigrationState.legacyDerivedCleared.ordinal {
            guard let sharedStorage = storage as? any Storage & AnyObject else {
                throw SharedContentMigrationError.storageFailure(
                    state: record.state,
                    reason: "estate storage is not a class instance; it has no shared VectorStore")
            }
            let vectorStore: VectorStore
            do {
                vectorStore = try VectorStore.shared(
                    for: sharedStorage, sidecarURL: VectorStore.defaultSidecarURL(for: storage))
            } catch {
                throw SharedContentMigrationError.storageFailure(
                    state: record.state, reason: "shared VectorStore lookup: \(error)")
            }
            var exactKeys: [VectorExactKey] = []
            for encoded in record.legacyVectorKeys {
                let parts = encoded.components(separatedBy: "|")
                guard parts.count == 3, let index = Int(parts[1]) else { continue }
                exactKeys.append(VectorExactKey(
                    itemID: parts[0], vectorIndex: index, modelID: parts[2]))
            }
            try await vectorStore.deleteVectors(keys: exactKeys)
            let iix = try await InvertedIndexStore.openForStorage(storage: storage)
            try await iix.open()
            try await iix.deleteAll()
            try await migrateSchema(of: storage, to: BasisStore.schemaDeclaration, admission: admission)
            try await BasisStore(storage: storage).deleteAll()
            try await migrateSchema(of: storage, to: CorpusProviderCountsStore.schemaDeclaration, admission: admission)
            try await CorpusProviderCountsStore(storage: storage).deleteAll()
            try await migrateSchema(of: storage, to: CorpusIndexStateStore.schemaDeclaration, admission: admission)
            try await CorpusIndexStateStore(storage: storage).clearAll()
            record.state = .legacyDerivedCleared
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        if record.state.ordinal < SharedContentMigrationState.legacySchemaRetired.ordinal {
            try await clearLegacyRemovedSources(storage: storage, state: record.state)
            try await migrateSchema(of: storage, to: SharedContentRetirement.declaration, admission: admission)
            for component in CorpusSchemaProfile.attachedComponentDeclarations {
                try await migrateSchema(of: storage, to: component, admission: admission)
            }
            try await migrateSchema(of: storage, to: CorpusSchemaProfile.attachedDeclaration, admission: admission)
            try await migrateSchema(of: storage, to: VectorRepresentationClaims.schemaDeclaration, admission: admission)
            record.state = .legacySchemaRetired
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        // 6. drawerIndexRebuilt — stream active Drawers in the intake's
        //    training order (`activeContentIDs()`) through the attached
        //    engine; checkpoint the cursor so a crash resumes mid-stream,
        //    right after the cursor's position in that same list
        //    (`sharedContentRebuildResumeIndex`). A resumed run then
        //    reconciles the ids before its resume point (see below), so the
        //    step never relies on the cursor alone for coverage. Bounded
        //    memory: IDs stream in pages through the adapter; the engine
        //    indexes one batch at a time.
        if record.state.ordinal < SharedContentMigrationState.drawerIndexRebuilt.ordinal {
            let engine = try await migrationEngine(
                handle: handle, storage: storage, source: source, models: embeddingModels)
            // Deferred-index window: the engine's vector
            // write path rebuilds the resident binary index from the full
            // snapshot per call — O(n) per Drawer, quadratic over a
            // 100k-drawer rebuild. The deferred window makes every write
            // O(batch) and rebuilds the resident index ONCE at publish.
            // Crash-safe: the vectors TABLE is the durable source of truth;
            // a crash inside the window loses only the resident index,
            // which the next open rebuilds from the table, and the resumed
            // run opens a fresh window.
            try await engine.sharedVectorStore.beginDeferredIndex()
            let allIDs = try await source.activeContentIDs()
            let cursorPosition = sharedContentRebuildResumeIndex(
                ids: allIDs, cursor: record.rebuildCursor)
            let resumeFrom = cursorPosition ?? 0
            var processed = record.rebuiltContentCount
            if cursorPosition == nil {
                // The cursor's Drawer left the list (retired or emptied)
                // between the interruption and this resume, so its position
                // is unknown. Walk the whole list: the engine skips every
                // Drawer whose index state is already current, so nothing is
                // indexed twice and nothing is skipped.
                migrationLog.error(
                    "shared-content migration: rebuild cursor not in the active list — rewalking from the start")
                processed = 0
            }
            let checkpointStride = 500
            var batchStart = resumeFrom
            while batchStart < allIDs.count {
                let batchEnd = min(batchStart + checkpointStride, allIDs.count)
                let batch = Array(allIDs[batchStart..<batchEnd])
                // Pure tokenization/stateless embedding fans out across the
                // engine's bounded worker cap; durable mutation remains one
                // deterministic serial writer. The cursor advances only after
                // the entire batch has committed.
                _ = try await engine.indexContentStructuralBatch(ids: batch, now: now)
                processed += batch.count
                record.rebuildCursor = batch.last
                record.rebuiltContentCount = processed
                try await store.save(record, now: now)
                batchStart = batchEnd
            }
            // Reconcile: a resumed run walks the ids before its resume point
            // through the same indexer. The engine skips every Drawer whose
            // index state is current (same revision, digest and index
            // version), so this is a no-op for ids the interrupted run
            // committed. It indexes any the cursor wrongly marked done: a
            // cursor written under a different list order can sit past ids
            // that were never indexed. The cursor is not moved here; a crash
            // in this pass leaves it at or past this point, so the next resume
            // reconciles at least this prefix.
            var reconcileStart = 0
            while reconcileStart < resumeFrom {
                let reconcileEnd = min(reconcileStart + checkpointStride, resumeFrom)
                _ = try await engine.indexContentStructuralBatch(
                    ids: Array(allIDs[reconcileStart..<reconcileEnd]), now: now)
                reconcileStart = reconcileEnd
            }
            try await engine.sharedVectorStore.publishResidentIndex()
            // Every listed id is covered once the reconcile pass ends, so the
            // final figure is the list's size, whatever the interrupted runs
            // counted.
            record.rebuildCursor = allIDs.last
            record.rebuiltContentCount = allIDs.count
            record.state = .drawerIndexRebuilt
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        if record.state.ordinal < SharedContentMigrationState.basesTrained.ordinal {
            try await migrateSchema(of: storage, to: BasisStore.schemaDeclaration, admission: admission)
            let engine = try await migrationEngine(
                handle: handle, storage: storage, source: source, models: embeddingModels)
            _ = try await engine.trainTrainableSlots(now: now)
            record.providerGenerations = Dictionary(
                uniqueKeysWithValues: await engine.providerGenerations()
                    .map { ($0.modelID, $0.basisDigest) })
            record.state = .basesTrained
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        // 8. providersCovered — backfill ONLY the missing (Drawer,
        //    provider) representations under each provider's CURRENT basis
        //    generation. The durable coverage rows are the resume
        //    authority: a cursor/progress figure may lag them, never lead.
        //    No BM25 rewrite, no counts refold, no covered-row rewrites.
        if record.state.ordinal < SharedContentMigrationState.providersCovered.ordinal {
            let engine = try await migrationEngine(
                handle: handle, storage: storage, source: source, models: embeddingModels)
            // Engine generations are the durable truth (atomic commits);
            // reconcile the record's bookkeeping to them on resume.
            record.providerGenerations = Dictionary(
                uniqueKeysWithValues: await engine.providerGenerations()
                    .map { ($0.modelID, $0.basisDigest) })
            try await engine.sharedVectorStore.beginDeferredIndex()
            _ = try await engine.backfillProviderCoverage(now: now)
            try await engine.sharedVectorStore.publishResidentIndex()
            record.state = .providersCovered
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        if record.state.ordinal < SharedContentMigrationState.verified.ordinal {
            let engine = try await migrationEngine(
                handle: handle, storage: storage, source: source, models: embeddingModels)
            try await verify(
                record: record, storage: storage, admission: admission, source: source, engine: engine)
            record.ensembleFingerprint = await engine.configurationFingerprint()
            record.state = .verified
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        // 10. reclaimPending — the lane is available from here; physical
        //    page reclamation runs via the maintenance surface and is
        //    retryable during a maintenance window.
        if record.state.ordinal < SharedContentMigrationState.reclaimPending.ordinal {
            if let introspectable = storage as? any StorageIntrospection,
               let stats = try? await introspectable.stats(now: now),
               let freelist = stats.freelistPageCount, let pageSize = stats.pageSize {
                record.estimatedReclaimableBytes = Int64(freelist) * Int64(pageSize)
            }
            record.state = .reclaimPending
            try await store.save(record, now: now)
            try checkFault(after: record.state)
        }

        // The rebuilt lane is verified: this hop has done its work, so a
        // format stamped below 1.1 moves to 1.1. A stamp already at or past
        // 1.1 is left as it is (the follow-on ensemble upgrade reaches here on
        // migrated estates). Physical page reclamation remains a retryable
        // maintenance step and does not gate the stamp.
        try await stampHopTargetIfBelow(storage: storage, now: now)

        // 11. complete — after physical reclamation through the maintenance API.
        //    `completeSharedContentReclaim` flips the final state; until
        //    then the record honestly reports reclaimPending.

        // Success: reset the circuit-breaker failure history.
        if record.circuitBreaker != nil {
            record.circuitBreaker = nil
            try await store.save(record, now: now)
        }
        return report(for: record)

        } catch {
            // Circuit-breaker: track consecutive identical failures.
            // `record.state` is the last COMMITTED state before the failing step.
            let errorDesc = (error as? SharedContentMigrationError)?.briefDescription
                ?? "\(error)".prefix(200).description
            let failingState = record.state
            var cb = record.circuitBreaker ?? CircuitBreakerState(
                failureCount: 0, lastFailureState: nil, lastFailureError: nil,
                parkedAt: nil, parkedUnderMigrationVersion: nil)
            if cb.lastFailureState == failingState && cb.lastFailureError == errorDesc {
                cb.failureCount += 1
            } else {
                // Different state or different error — reset the streak counter.
                cb.failureCount = 1
                cb.lastFailureError = errorDesc
                cb.lastFailureState = failingState
            }
            if cb.failureCount >= sharedContentCircuitBreakerThreshold {
                let parkedAt = ISO8601DateFormatter().string(from: now)
                cb.parkedAt = parkedAt
                cb.parkedUnderMigrationVersion = sharedContentMigrationVersion
                migrationLog.error(
                    "shared-content migration parked after \(cb.failureCount, privacy: .public) identical failures at \(failingState.rawValue, privacy: .public): \(errorDesc, privacy: .public)")
            }
            record.circuitBreaker = cb
            // Best-effort save of circuit-breaker state. If the storage itself
            // is broken (same cause as the step failure), this save may also fail;
            // we discard that error and surface the original step failure.
            try? await store.save(record, now: now)
            throw error
        }
    }

    // MARK: - Steps

    private func checkFault(after state: SharedContentMigrationState) throws {
        if let fault = _sharedContentFaultAfter, fault == state {
            _sharedContentFaultAfter = nil
            throw SharedContentMigrationError.injectedFault(after: state)
        }
    }

    private func report(for record: SharedContentMigrationRecord) -> SharedContentMigrationReport {
        SharedContentMigrationReport(
            state: record.state,
            legacyChunkCount: record.legacyChunkCount ?? record.legacyChunkIDs.count,
            legacyVectorKeyCount: record.legacyVectorKeyCount ?? record.legacyVectorKeys.count,
            rebuiltContentCount: record.rebuiltContentCount,
            estimatedReclaimableBytes: record.estimatedReclaimableBytes)
    }

    /// The migration's engine over the estate's wired configuration:
    /// the registered attached engine when present, else a fresh one.
    private func migrationEngine(
        handle: EstateHandle,
        storage: any Storage,
        source: LocusDrawerCorpusContentSource,
        models: [EmbeddingModel]
    ) async throws -> CorpusContentEngine {
        if let registered = migrationRegisteredCorpus(for: handle) { return registered }
        return try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(
                mode: .attached, indexUnit: .wholeContent),
            source: source,
            models: models)
    }
}
#endif
