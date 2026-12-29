// GeniusLocusKit+close.swift
//
// Over 150 lines: close(_:) is one function; splitting its body would be a logic change.
// The coordinator surface is described in GeniusLocusKit+estate.swift.

import Foundation
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

public extension GeniusLocusKit {

    // MARK: - close

    /// Close an estate and remove it from the registry.
    ///
    /// Drops the handle's registry entry first, before any await, so a path
    /// that resumes during close finds the handle not open (`estate(for:)`,
    /// `openStorage` and `isStillOpen` all answer so). Then joins the matrix
    /// worker, calls `LocusKit.Estate.close()` on the live actor (a no-op
    /// today), drops the other per-estate entries for the
    /// handle, and last calls `storage.close()` on the backing SQLite
    /// connection to release the file lock.
    ///
    /// "All" is literal and load-bearing: EVERY per-estate registry is
    /// cleared, both when `LocusKit.Estate.close()` throws and when it succeeds, and so
    /// is the recall settings slot when it names the handle (the settings in
    /// force return to `.unset` with it), because handles
    /// are equal across reopens and anything left behind resolves on the next
    /// open of the same estate as state the caller never registered. A handle
    /// that is not open throws `.estateNotOpen` before anything is cleared.
    /// `closeClearsEveryPerEstateRegistry` in
    /// `Tests/GeniusLocusKitTests/EstateCloseCompletenessTests.swift` checks
    /// that no per-estate registry holds an entry for the handle after close.
    /// Values that own a worker, a lease, or a connection are torn down BEFORE
    /// their entry is dropped — see `corpusKits` and `schedulers` below.
    ///
    /// Storage close contract: GLK retains the caller's `Storage` in
    /// `storages[handle]` so grant stores and sub-stores share the same
    /// SQLite file. On close, GLK calls `storage.close()` to release
    /// the connection. Callers must not use the `Storage` instance after
    /// passing it to `open`/`provision` and then calling `close`.
    ///
    /// The handle is stale from the start of this call; `estate(for:)`
    /// lookups throw `.estateNotOpen` from then on. The estate cannot be
    /// opened again until this call returns or throws: `open` throws
    /// `.duplicateEstate` while it runs (`closingHandles`).
    ///
    /// Double-close safe: a stale handle raises `.estateNotOpen`,
    /// which the caller can ignore.
    ///
    /// - Throws: `.estateNotOpen` if the handle is not in the registry.
    func close(_ handle: EstateHandle) async throws {
        guard let estate = registry[handle] else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        // Capture the storage before clearing the map entries so we can close it
        // after all registry cleanup. The registry entry is dropped here, before
        // the first await, and the storage last, so a path that resolves its
        // storage afresh (`openStorage`, which checks the registry) cannot read
        // through it during close, and a write resuming in one of close's awaits
        // fails its `isStillOpen` check; one that already holds the storage can
        // read through it, until it ends. `estate` stays in its local for the
        // flush below.
        let storage = storages[handle]
        registry[handle] = nil
        // Until close returns or throws, `open` refuses this estate
        // (`duplicateEstate`): the clearing below would wipe a new open's state.
        closingHandles.insert(handle)
        defer { closingHandles.remove(handle) }
        // Fence and join matrix work before either underlying estate or storage
        // can close. A reopened equal handle must never inherit its worker.
        mountStates[handle] = .draining
        let matrixWorker = matrixRefreshWorkers[handle]
        await matrixWorker?.close()
        matrixRecordStores[handle] = nil
        do {
            try await estate.close()
        } catch {
            diaryStores[handle] = nil
            kgStores[handle] = nil
            fingerprintStores[handle] = nil
            matrixTiers[handle] = nil
            matrixRefreshWorkers[handle] = nil
            matrixFrozenHandles.remove(handle)
            matrixRecordStores[handle] = nil
            nodeTopologyProviders[handle] = nil
            // Drop the recall accelerators. Both are caller-registered pure
            // score lookups with no lazy re-mint, so a reopened estate scores
            // their columns at 0.0 until the caller registers again.
            graphCaches[handle] = nil
            preferenceStores[handle] = nil
            // Drop the subject-backfill rider. Handles are equal across
            // reopens, so leaving this entry lets a reopened estate resolve to
            // a producer that was never re-registered — drainStatuses renders
            // the subject_backfill lane as live and subjectBackfillSweep, which
            // authorises on map presence alone, hands drawer content to it.
            subjectProducers[handle] = nil
            subjectBackfillWaits[handle] = nil
            spanEncodeFailing[handle] = nil
            #if DEBUG
            receiverAcceptanceDecisions[handle] = nil
            #endif
            #if MOOTX01_DEVELOPER
            signalLogByHandle[handle] = nil
            #endif
            // Release the standing-signal scheduler's signals drain lease
            // BEFORE dropping the scheduler entry, the same ordering discipline
            // the corpusKits drop below follows. `DrainLease.release()` is
            // ownership-guarded — it removes the lease file only when this
            // process holds it — so it can never clobber another drainer's
            // record. The scheduler owns no background task or timer of its
            // own (`tick(now:)` is caller-driven), so once the lease is
            // released the reference itself is safe to drop; that also
            // releases the scheduler's queue.sqlite connection.
            schedulers[handle]?.drainLease?.release()
            schedulers[handle] = nil
            // Drop the per-estate queue, its HLC and the recall-trace writer's
            // pass chain and back-off. No drain worker to cancel: the queue's
            // GLK drains run on call; the lease is a drainer concern.
            dreamingQueues[handle] = nil
            dreamingHLCs[handle] = nil
            recallTraceWriteChains[handle] = nil
            recallTraceCalm[handle] = nil
            // Cancel the Corpus's ingest drain worker and drop its queue
            // (CorpusKit owns the encode pipeline) BEFORE releasing the corpus
            // registration, so no orphan worker outlives the estate.
            await corpusKits[handle]?.dropIngestQueue()
            corpusKits[handle] = nil
            encodeOwedCache[handle] = nil
            vectorStores[handle] = nil
            corpusIndexStates[handle] = nil
            spanEncoders[handle] = nil
            bulkSpanEncoders[handle] = nil
            encoderLaneOffLogged.remove(handle)
            factExtractorRecipeIDs[handle] = nil
            localExecutionInputProviders[handle] = nil
            preferredWorkerConfigurations[handle] = nil
            factExtractors[handle] = nil
            factQualifiers[handle] = nil
            factQualificationPolicies[handle] = nil
            factQualificationLanguages[handle] = nil
        latticeScorers[handle] = nil
            spanRerankSources[handle] = nil
            pairScorers[handle] = nil
            bulkPairScorers[handle] = nil
            // Derived-rebuild span depth (moot_rebuild_status) and span
            // generation: remove both so a reopened same-estate handle never
            // inherits a stale span, and a span token issued before this
            // close (a background run that outlives it) closes nothing of a
            // later open.
            derivedRebuildDepth[handle] = nil
            derivedRebuildGenerations[handle] = nil
            rebuildProgressBoxes[handle] = nil
            centroidRebuildProgressObservers[handle] = nil
            factVectorDeferrals[handle] = nil
            pendingRoomRollups[handle] = nil
            rootRebuildsOwed.remove(handle)
            roomRollupsLanded[handle] = nil
            roomRollupsInFlight[handle] = nil
            serveTransports[handle] = nil
            // The duty-queue single-occupancy set and the host-supplied
            // batch limits are per-estate registries like any other — handles
            // are equal across reopens, so leaving either behind lets a
            // reopened estate inherit a stale in-process "already queued"
            // marker (silently dropping a duty enqueue that should have gone
            // through) or a batch-limit override the caller never re-supplied
            // for this open.
            dutyQueued[handle] = nil
            pendingRetrainReasons[handle] = nil
            dutyLimitsByHandle[handle] = nil
            dutyCensusByHandle[handle] = nil
            // The union-best fetch cache and its generation: handles are equal
            // across reopens, so a reopened estate must not serve a pool read
            // before the close. With the cache gone the generation restarts.
            recallFetchCaches[handle] = nil
            recallGenerations[handle] = nil
            retrainEntryCensusCursors[handle] = nil
            lastRecallReadCounts[handle] = nil
            anomalySweepOwedByHandle[handle] = nil
            factVectorCursors[handle] = nil
            retiredFactSweepCursors[handle] = nil
            factsBackfillCursors[handle] = nil
            // Cancel the detached import-tail fact pass before dropping it:
            // it checks for cancellation before each fact's row write, after
            // the fact's vectors are in hand on the batch and the per-fact
            // encode alike, so it writes no further row and stops at its next
            // page; its finish finds no entry with its serial, so it leaves
            // the span depth (dropped above) alone.
            factVectorPasses[handle]?.task.cancel()
            factVectorPasses[handle] = nil
            lastReindexCompleted[handle] = nil
            mountStates[handle] = nil
            // Drop the sync engine so no engine reference outlives the estate.
            syncEngines[handle] = nil
            dropGrantSurface(for: handle)
            // The recall settings slot: see the matching comment below.
            if recallSettingsHandle == handle {
                recallSettingsHandle = nil
                recallSettingsState = .unset
            }
            // Release the storage connection even on estate flush failure so
            // the SQLite file lock is freed and the file can be reopened.
            storages[handle] = nil
            await storage?.close()
            throw GeniusLocusKitError.underlyingEstateFailure(reason: "\(error)")
        }
        diaryStores[handle] = nil
        kgStores[handle] = nil
        fingerprintStores[handle] = nil
        matrixTiers[handle] = nil
        matrixRefreshWorkers[handle] = nil
        matrixFrozenHandles.remove(handle)
        matrixRecordStores[handle] = nil
        nodeTopologyProviders[handle] = nil
        // Drop the recall accelerators. Both are caller-registered pure
        // score lookups with no lazy re-mint, so a reopened estate scores
        // their columns at 0.0 until the caller registers again.
        graphCaches[handle] = nil
        preferenceStores[handle] = nil
        // Drop the subject-backfill rider. Handles are equal across reopens,
        // so leaving this entry lets a reopened estate resolve to a producer
        // that was never re-registered — drainStatuses renders the
        // subject_backfill lane as live and subjectBackfillSweep, which
        // authorises on map presence alone, hands drawer content to it.
        subjectProducers[handle] = nil
        subjectBackfillWaits[handle] = nil
        spanEncodeFailing[handle] = nil
        #if DEBUG
        receiverAcceptanceDecisions[handle] = nil
        #endif
        #if MOOTX01_DEVELOPER
        signalLogByHandle[handle] = nil
        #endif
        // Release the standing-signal scheduler's signals drain lease BEFORE
        // dropping the scheduler entry, the same ordering discipline the
        // corpusKits drop below follows. `DrainLease.release()` is
        // ownership-guarded — it removes the lease file only when this process
        // holds it — so it can never clobber another drainer's record. The
        // scheduler owns no background task or timer of its own (`tick(now:)`
        // is caller-driven), so once the lease is released the reference itself
        // is safe to drop; that also releases the scheduler's queue.sqlite
        // connection.
        schedulers[handle]?.drainLease?.release()
        schedulers[handle] = nil
        // Drop the per-estate queue, its HLC and the recall-trace writer's
        // pass chain and back-off. No drain worker to cancel: the queue's
        // GLK drains run on call; the lease is a drainer concern.
        dreamingQueues[handle] = nil
        dreamingHLCs[handle] = nil
        recallTraceWriteChains[handle] = nil
        recallTraceCalm[handle] = nil
        // Drop corpus and vector store registrations. Set by provision() and by
        // registerCorpus/registerVectorStore; released with the estate.
        // Cancel the Corpus's ingest drain worker and drop its queue (CorpusKit
        // owns the encode pipeline) BEFORE releasing the corpus registration, so
        // no orphan worker outlives the estate.
        await corpusKits[handle]?.dropIngestQueue()
        corpusKits[handle] = nil
        encodeOwedCache[handle] = nil
        vectorStores[handle] = nil
        corpusIndexStates[handle] = nil
        spanEncoders[handle] = nil
        bulkSpanEncoders[handle] = nil
        encoderLaneOffLogged.remove(handle)
        factExtractorRecipeIDs[handle] = nil
        localExecutionInputProviders[handle] = nil
        preferredWorkerConfigurations[handle] = nil
        factExtractors[handle] = nil
        factQualifiers[handle] = nil
        factQualificationPolicies[handle] = nil
        factQualificationLanguages[handle] = nil
        latticeScorers[handle] = nil
        spanRerankSources[handle] = nil
        pairScorers[handle] = nil
        bulkPairScorers[handle] = nil
        derivedRebuildDepth[handle] = nil
        derivedRebuildGenerations[handle] = nil
        rebuildProgressBoxes[handle] = nil
        centroidRebuildProgressObservers[handle] = nil
        factVectorDeferrals[handle] = nil
        pendingRoomRollups[handle] = nil
        rootRebuildsOwed.remove(handle)
        roomRollupsLanded[handle] = nil
        roomRollupsInFlight[handle] = nil
        serveTransports[handle] = nil
        dutyQueued[handle] = nil
        pendingRetrainReasons[handle] = nil
        dutyLimitsByHandle[handle] = nil
        dutyCensusByHandle[handle] = nil
        // The union-best fetch cache and its generation: see the matching
        // comment above.
        recallFetchCaches[handle] = nil
        recallGenerations[handle] = nil
        retrainEntryCensusCursors[handle] = nil
        lastRecallReadCounts[handle] = nil
        anomalySweepOwedByHandle[handle] = nil
        factVectorCursors[handle] = nil
        retiredFactSweepCursors[handle] = nil
        factsBackfillCursors[handle] = nil
        // Cancel the detached import-tail fact pass before dropping it: it
        // checks for cancellation before each fact's row write, after the
        // fact's vectors are in hand on the batch and the per-fact encode
        // alike, so it writes no further row and stops at its next page; its
        // finish finds no entry with its serial, so it leaves the span depth
        // (dropped above) alone.
        factVectorPasses[handle]?.task.cancel()
        factVectorPasses[handle] = nil
        lastReindexCompleted[handle] = nil
        mountStates[handle] = nil
        // Drop the sync engine so no engine reference outlives the estate.
        syncEngines[handle] = nil
        dropGrantSurface(for: handle)
        // Handles are equal across reopens; with the slot cleared,
        // persistedRecallSettings answers nil and the setters notPersisted, as
        // for no installed estate, and the settings in force return to unset,
        // so the next estate is not served under them.
        if recallSettingsHandle == handle {
            recallSettingsHandle = nil
            recallSettingsState = .unset
        }
        // Release the backing Storage connection so the SQLite file lock is freed.
        // storages[handle] was captured before cleanup; nil it and close the
        // connection now that all per-estate map entries are cleared and no
        // actor-isolated path can reach the storage.
        storages[handle] = nil
        await storage?.close()
        GLKLog.kit.info("closed estate \(handle.estateUUID, privacy: .public)")

        // Telemetry: emit mount-state transition to unmounted.
        // Emitted after all registry cleanup so the closed state is authoritative.
        Intellectus.report(.metric(
            name: GLKMetricName.mountStateTransition,
            value: 1.0,
            tags: ["estate_id": handle.estateUUID.uuidString, "state": "unmounted"],
            ts: Date().timeIntervalSince1970
        ))
    }
}
