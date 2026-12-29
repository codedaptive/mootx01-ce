// CorpusContentEngine+TrainSlotsBody.swift
// One function of 464 lines; stays whole under the small-files conversion's no-logic-change rule.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    /// The training pass behind `trainTrainableSlots`. With `stagesBasis`
    /// false each provider's commit writes its basis row with its counts.
    /// With `stagesBasis` true (the reindex) each commit writes the counts,
    /// references, subsumed markers and sentinels but not the basis row, and
    /// the basis rows come back in `staged` for the reindex to publish with
    /// its shadow generation. Either way the slot serves the new basis in
    /// memory from its commit on, and the basis-generation counter is bumped.
    /// `onlyModelIDs`, when given, limits the pass to those trainable slots.
    func trainSlots(
        now: Date, force: Bool, budget: RetrainingBudget?,
        boundedIDs: [CorpusContentID]?, stagesBasis: Bool, onlyModelIDs: Set<String>? = nil
    ) async throws -> (digests: [String: String], staged: [PersistedBasis]) {
        // Publication replaces the base snapshot and deletes only reference
        // deltas represented by that snapshot. Prevent a reentrant admission
        // from publishing a post-snapshot reference before that deletion.
        await acquireCountsAdmission()
        defer { releaseCountsAdmission() }
        let indexedStates = Dictionary(uniqueKeysWithValues:
            try await indexState.allStates()
                .filter { $0.contentID != Self.feedCursorRowID }
                .map { ($0.contentID, $0) })
        // Reset the per-pass decision seam before any path is chosen.
        // Placement here (before the slot loop) ensures no stale decision from
        // a prior pass survives into the current guard evaluation.
        _trainingPathDecisions.removeAll()
        var digests: [String: String] = [:]
        var staged: [PersistedBasis] = []
        var jobs: [ProviderTrainingJob] = []
        for slotIndex in slots.indices {
            let modelID = slots[slotIndex].provider.modelID
            guard let blob = slots[slotIndex].freshBasisBlob,
                  let fresh = slots[slotIndex].provider as? any TrainableEmbeddingBasis,
                  onlyModelIDs?.contains(modelID) ?? true
            else { continue }
            // Every slot (trained or untrained) enters the job queue; the guard
            // loop below decides per job whether it is skipped (non-forced,
            // established, counts restorable), published on the counts path, or
            // deferred to the corpus-path fan-out.
            jobs.append(ProviderTrainingJob(
                slotIndex: slotIndex,
                modelID: modelID,
                modelVersion: slots[slotIndex].provider.modelVersion,
                freshBasisBlob: blob,
                witness: fresh))
        }

        let allIDs: [CorpusContentID]
        if let boundedIDs { allIDs = boundedIDs }
        else { allIDs = try await source.activeContentIDs() }
        guard !allIDs.isEmpty else { return (digests, staged) }

        // Counts-path attempt (serial, on actor) before the corpus-path
        // fan-out. Each job is skipped (non-forced, established, counts
        // restorable), published here (counts path), or deferred to
        // prepareProviderTraining (corpus path). The guard sequence is strict: the
        // first failure records a named reason and falls to the corpus path.
        var remainingJobs: [ProviderTrainingJob] = []
        // Track total trained slots for the generation-counter bump. Counts-path
        // and corpus-path publications both count as successful retrains.
        var trainedSlotsCount = 0

        for job in jobs {
            if budget != nil {
                _trainingPathDecisions[job.modelID] = .corpus(.notCountsCapable)
                remainingJobs.append(job)
                continue
            }
            // Load the persisted basis row once; used for the firstTrain check and Guard 5.
            let basisRow = try await basisStore.load(
                modelID: job.modelID, modelVersion: job.modelVersion)

            // firstTrain: no persisted basis row exists for this provider key, OR
            // the slot opened untrained (never trained, or the persisted row was
            // refused for format-version skew) — either way there is no current
            // basis to restore around, so this is a from-scratch training, forced
            // or not. A slot past this guard holds an established basis.
            guard basisRow != nil, slots[job.slotIndex].basisDigest != Self.untrainedDigest else {
                _trainingPathDecisions[job.modelID] = .corpus(.firstTrain)
                remainingJobs.append(job)
                continue
            }

            // Guard 2: restore miss. The counts row is absent, holds the empty
            // invalidation sentinel, or carries another codec version's frame —
            // exactly the cases in which restoreCounts returns false, decided by
            // the store's one predicate. The counts path cannot run around counts
            // it cannot restore, so the slot retrains on the corpus path, forced or
            // not. Decided before the capability probe and the fold-safe guard so a
            // miss is named as a miss, whatever the pending delta. The current frame
            // is the counts header of a fresh instance from the factory blob.
            let frameProbe = try job.witness.reconstructBasis(from: job.freshBasisBlob)
            guard let frameTrainable = frameProbe as? any TrainableEmbeddingBasis else {
                _trainingPathDecisions[job.modelID] = .corpus(.notCountsCapable)
                remainingJobs.append(job)
                continue
            }
            if try await countsStore.restoreMisses(
                modelID: job.modelID, modelVersion: job.modelVersion,
                currentFrame: frameTrainable.serializeCounts()) {
                _trainingPathDecisions[job.modelID] = .corpus(.noCountsRow)
                remainingJobs.append(job)
                continue
            }

            // Non-force established-slot skip: an established basis whose counts
            // restore does not miss records its current digest and is skipped —
            // the drift gate owns WHEN a retrain fires. The decision seam records
            // nothing for skipped slots (nil/absent semantics); callers can distinguish
            // a skip from any training decision by checking for nil from
            // _trainingPathDecision(for:).
            if !force {
                digests[job.modelID] = slots[job.slotIndex].basisDigest
                continue
            }

            // Guard 3: capability probe — reconstruct a fresh instance and call
            // finalizeFromCounts(). Returns false for LSA (it keeps the
            // corpus path and re-tokenizes at refactor time — the escape clause
            // documented in the design doc §3). finalizeFromCounts() may mutate
            // the probe instance; it is discarded after this guard.
            let capabilityProbe = try job.witness.reconstructBasis(from: job.freshBasisBlob)
            guard let probeTrainable = capabilityProbe as? any TrainableEmbeddingBasis,
                  probeTrainable.finalizeFromCounts()
            else {
                _trainingPathDecisions[job.modelID] = .corpus(.notCountsCapable)
                remainingJobs.append(job)
                continue
            }

            // Guard 4: pending-delta safety.
            // pending = non-subsumed references for (modelID, modelVersion) — content
            // that was admitted after the last publication but is not yet in the base.
            // RI (RandomIndexing): countsDeltaFoldSafe == false because float context
            // vector addition is not associative; a non-empty delta forces corpus path.
            // LSA: countsDeltaFoldSafe == false (its counts blob holds no TF rows).
            let allRefs = try await countsStore.references(
                modelID: job.modelID, modelVersion: job.modelVersion)
            let pendingRefs = allRefs.filter { !$0.isSubsumed }
            if !pendingRefs.isEmpty && !job.witness.countsDeltaFoldSafe {
                _trainingPathDecisions[job.modelID] = .corpus(.deltaNotFoldSafe)
                remainingJobs.append(job)
                continue
            }

            // Guard 5: population guard.
            // LHS: basisRow.trainedChunkCount — resolved records folded at publication
            //   (the corpus-path publication) — the frozen base. A direct training
            //   commits the basis row with its counts row in one transaction. A reindex
            //   commits the counts at training and writes the basis row only in its
            //   publish transaction, so after a killed reindex the counts row can be ahead
            //   of this frozen base; this population check catches that only when the
            //   document count differs.
            // RHS: allIDs.count — current listed IDs from source.activeContentIDs().
            // Require basisRow.trainedChunkCount + pending.count == allIDs.count.
            // This is population-consistent BY CONSTRUCTION: skipped IDs (section C)
            // become non-subsumed reference rows after corpus-path publication, so they
            // appear in pending on the next pass. A revision or removal drives
            // LHS != RHS → corpus path. PersistedCounts.documentCount is NEVER used
            // here (it is the LIVE monotonic anchor, not the frozen base).
            guard let frozenBase = basisRow,
                  frozenBase.trainedChunkCount + pendingRefs.count == allIDs.count
            else {
                _trainingPathDecisions[job.modelID] = .corpus(.populationMismatch)
                remainingJobs.append(job)
                continue
            }

            // Guard 6: delta fold.
            // pendingRefs may be empty (countsRestore case: the existing basis already
            // reflects the full corpus). An empty pending set flows through the SAME
            // counts path with zero folds: restore counts, finalize, publish
            // (identical-bytes basis upsert with trainedAt = now, persistCounts, no
            // reference deletes), install slot, bump generation, record countsRestore.
            // The win is ZERO TEXT PAGING — publication is never skipped.
            // Reconstruct TWO fresh instances from the factory blob:
            //   serving — trained and finalized; will be installed as the slot provider.
            //   newAccum — same state; will replace the slot's counts accumulator for
            //              ongoing ingest folds.
            let servingProvider = try job.witness.reconstructBasis(from: job.freshBasisBlob)
            guard let servingTrainable = servingProvider as? any TrainableEmbeddingBasis else {
                _trainingPathDecisions[job.modelID] = .corpus(.notCountsCapable)
                remainingJobs.append(job)
                continue
            }
            let newAccumProvider = try job.witness.reconstructBasis(from: job.freshBasisBlob)
            guard let newAccumTrainable = newAccumProvider as? any TrainableEmbeddingBasis else {
                _trainingPathDecisions[job.modelID] = .corpus(.notCountsCapable)
                remainingJobs.append(job)
                continue
            }

            // Restore the persisted counts into BOTH instances. The store prefers v4
            // integer-keyed term rows and falls back to the legacy single blob — the
            // same decision point as the on-open restore path, kept in the store so the
            // two paths cannot diverge.
            //
            // Both restores must be attempted before checking the results. Guard 2
            // already decided the restore-miss cases, so a false here is a defensive
            // race guard: the counts row changed to a miss (deleted, overwritten with
            // the invalidation sentinel, or rewritten in another frame version)
            // between Guard 2 and this read. The counts path cannot proceed for this
            // job — fall back to the corpus path under the same reason.
            let restoredServing = try await countsStore.restoreCounts(
                into: servingTrainable,
                modelID: job.modelID, modelVersion: job.modelVersion)
            let restoredAccum = try await countsStore.restoreCounts(
                into: newAccumTrainable,
                modelID: job.modelID, modelVersion: job.modelVersion)
            guard restoredServing && restoredAccum else {
                _trainingPathDecisions[job.modelID] = .corpus(.noCountsRow)
                remainingJobs.append(job)
                continue
            }

            // For each pending ref sorted by contentID ascending: resolve the record
            // from the source and fold into BOTH instances. Count every record() call
            // (bodies-paged metric exposed via the decision enum).
            let sortedPending = pendingRefs.sorted { $0.contentID < $1.contentID }
            var bodiesPaged = 0
            var unresolvable = false
            for ref in sortedPending {
                guard let record = try await source.record(for: ref.contentID) else {
                    // pendingUnresolvable: discard the counts-path attempt entirely.
                    // Corpus publication replaces refs with subsumed markers for
                    // trained content and sentinels for listed IDs still unresolved.
                    _trainingPathDecisions[job.modelID] = .corpus(.pendingUnresolvable)
                    unresolvable = true
                    break
                }
                servingTrainable.addToCounts(text: record.effectiveDenseText)
                newAccumTrainable.addToCounts(text: record.effectiveDenseText)
                bodiesPaged += 1
            }
            if unresolvable {
                remainingJobs.append(job)
                continue
            }

            // Guard 7: finalize. Guaranteed true by the Guard 3 probe; treat false as
            // notCountsCapable defensively (should never happen if the probe was correct).
            guard servingTrainable.finalizeFromCounts() else {
                _trainingPathDecisions[job.modelID] = .corpus(.notCountsCapable)
                remainingJobs.append(job)
                continue
            }
            let countsBasisBlob = servingTrainable.serializeBasis()
            let countsBasisDigest = CorpusContentDigest.digest(countsBasisBlob)
            let countsDocumentCount = frozenBase.trainedChunkCount + pendingRefs.count

            // Guard 8: publication — same shape as the corpus-path transaction.
            // CRITICAL ordering: per-reference delete instead of deleteReferences.
            // Existing subsumed markers must survive — they are consumed by delayed
            // admissions that already held a training-snapshot marker when the last
            // corpus-path publication ran. deleteReferences would erase them.
            if _trainFaultBeforeCommitModelID == job.modelID {
                _trainFaultBeforeCommitModelID = nil
                throw CorpusKitError.invalidConfiguration(
                    "injected training fault before commit: \(job.modelID)")
            }
            let countsBasisRow = PersistedBasis(
                modelID: job.modelID, modelVersion: job.modelVersion,
                basis: countsBasisBlob, trainedAt: now,
                trainedChunkCount: countsDocumentCount)
            let basisStoreRef = basisStore
            let countsStoreRef = countsStore
            let pendingToDelete = sortedPending
            let modelIDForTxn = job.modelID
            let modelVersionForTxn = job.modelVersion
            try await storage.transaction(isolation: .serializable) { txn in
                if !stagesBasis {
                    try await basisStoreRef.upsert(countsBasisRow, into: txn.rowStore)
                }
                // Routed through persistCounts so vocabulary-scale providers write
                // as term rows rather than one bind.
                try await countsStoreRef.persistCounts(
                    provider: newAccumTrainable,
                    modelID: modelIDForTxn,
                    modelVersion: modelVersionForTxn,
                    documentCount: countsDocumentCount,
                    vocabSize: newAccumTrainable.countsVocabularySize,
                    updatedAt: now,
                    into: txn.rowStore)
                // Per-reference delete: consume only the folded pending refs.
                // DO NOT call deleteReferences here — that deletes ALL refs
                // (including subsumed markers needed for delayed admissions).
                for ref in pendingToDelete {
                    try await countsStoreRef.deleteReference(
                        modelID: modelIDForTxn, modelVersion: modelVersionForTxn,
                        contentID: ref.contentID, into: txn.rowStore)
                }
            }

            // Install the counts-path result into the slot (same fields as the
            // corpus-path publication below).
            let slotIdx = job.slotIndex
            slots[slotIdx].provider = servingProvider
            slots[slotIdx].basisDigest = countsBasisDigest
            slots[slotIdx].countsAccumulator = newAccumTrainable
            slots[slotIdx].countsDocumentCount = countsDocumentCount
            slots[slotIdx].growthTermDigests = []
            slots[slotIdx].countsVocabAnchor = newAccumTrainable.countsVocabularySize
            digests[job.modelID] = countsBasisDigest
            if stagesBasis { staged.append(countsBasisRow) }
            trainedSlotsCount += 1

            if _trainFaultAfterModelID == job.modelID {
                _trainFaultAfterModelID = nil
                throw CorpusKitError.invalidConfiguration(
                    "injected training fault after commit: \(job.modelID)")
            }

            // Guard 9: record the decision.
            _trainingPathDecisions[job.modelID] = pendingRefs.isEmpty
                ? .countsRestore
                : .countsDeltaFold(folded: pendingRefs.count)
        }
        // Remaining jobs (counts-path failures) go to the corpus-path fan-out.
        jobs = remainingJobs

        let cap = budget == nil
            ? Self.providerTrainingParallelism(
                contentCount: allIDs.count, providerCount: jobs.count)
            : max(1, jobs.count)
        let trainingSource = source

        var start = 0
        while start < jobs.count {
            let end = min(start + cap, jobs.count)
            var prepared = [PreparedProviderTraining?](
                repeating: nil, count: end - start)
            try await withThrowingTaskGroup(
                of: (Int, PreparedProviderTraining, RetrainingOutcome).self
            ) { group in
                for offset in 0..<(end - start) {
                    let job = jobs[start + offset]
                    group.addTask {
                        let (prepared, outcome) = try await Self.prepareProviderTraining(
                            job: job,
                            allIDs: allIDs,
                            indexedStates: indexedStates,
                            source: trainingSource,
                            now: now,
                            budget: budget)
                        return (offset, prepared, outcome)
                    }
                }
                for try await (offset, result, outcome) in group {
                    guard outcome == .completed else {
                        if case .skipped(let reason) = outcome {
                            throw CorpusKitError.retrainingSkipped(reason)
                        }
                        continue
                    }
                    prepared[offset] = result
                }
            }

            // Publication is deterministic and crash-resumable: each provider
            // commits atomically in configured slot order (its basis row too,
            // unless staged for the reindex's publish).
            for result in prepared.compactMap({ $0 }) {
                let modelID = result.job.modelID
                if _trainFaultBeforeCommitModelID == modelID {
                    _trainFaultBeforeCommitModelID = nil
                    throw CorpusKitError.invalidConfiguration(
                        "injected training fault before commit: \(modelID)")
                }
                let basisStore = self.basisStore
                let countsStore = self.countsStore
                let skippedForTxn = result.skippedIDs
                let indexedStatesForTxn = indexedStates
                let nowForTxn = now
                try await storage.transaction(isolation: .serializable) { txn in
                    if !stagesBasis {
                        try await basisStore.upsert(result.basisRow, into: txn.rowStore)
                    }
                    // Routed through persistCounts so a provider whose counts scale with
                    // vocabulary is written as term rows rather than one bind.
                    try await countsStore.persistCounts(
                        provider: result.countsAccumulator,
                        modelID: result.countsRow.modelID,
                        modelVersion: result.countsRow.modelVersion,
                        documentCount: result.countsRow.documentCount,
                        vocabSize: result.countsRow.vocabSize,
                        updatedAt: result.countsRow.updatedAt,
                        into: txn.rowStore,
                        // The training commit is the full-corpus retrain the
                        // migration queues, so this is the one write path
                        // entitled to replace the invalidation sentinel. Every
                        // other path leaves it standing.
                        clearsInvalidation: true)
                    try await countsStore.deleteReferences(
                        modelID: result.job.modelID,
                        modelVersion: result.job.modelVersion,
                        into: txn.rowStore)
                    for reference in result.subsumedReferences {
                        try await countsStore.upsertReference(
                            reference, into: txn.rowStore)
                    }
                    // Upsert sentinel reference rows for IDs listed in
                    // activeContentIDs() but resolved nil during corpus preparation.
                    // ORDERING MATTERS: this upsert runs AFTER deleteReferences
                    // so the sentinel rows are not silently erased by the delete.
                    // Rationale: an identity listed but unresolved at publication is
                    // by definition not in the trained base — exactly what a
                    // non-subsumed reference row means. This keeps
                    // trainedChunkCount + |pending| == |allIDs| population-consistent
                    // by construction, so the counts-path population guard passes
                    // on the next pass once the identity becomes resolvable.
                    // Sentinel revision/digest: taken from indexed state when present
                    // (the last successfully indexed revision), else revision 0 /
                    // digest "" to signal "never indexed". The sentinel must never
                    // be treated as subsumed, so its flags carry no subsumed bit.
                    for skippedID in skippedForTxn {
                        let indexed = indexedStatesForTxn[skippedID]
                        try await countsStore.upsertReference(
                            PersistedCountsReference(
                                modelID: result.job.modelID,
                                modelVersion: result.job.modelVersion,
                                contentID: skippedID,
                                revision: indexed?.revision ?? 0,
                                digest: indexed?.digest ?? "",
                                updatedAt: nowForTxn,
                                growthTermDigests: []),
                            into: txn.rowStore)
                    }
                }
                // Log skipped IDs at warning level outside the transaction closure.
                for skippedID in result.skippedIDs {
                    let mid = result.job.modelID
                    contentEngineLog.warning(
                        "trainTrainableSlots: source returned nil for listed ID \(skippedID, privacy: .public) during corpus preparation for \(mid, privacy: .public) — sentinel reference row written")
                }
                let slotIndex = result.job.slotIndex
                slots[slotIndex].provider = result.provider
                slots[slotIndex].basisDigest = result.basisDigest
                slots[slotIndex].countsAccumulator = result.countsAccumulator
                slots[slotIndex].countsDocumentCount =
                    result.countsRow.documentCount
                slots[slotIndex].growthTermDigests = []
                slots[slotIndex].countsVocabAnchor = result.countsRow.vocabSize
                digests[modelID] = result.basisDigest
                if stagesBasis { staged.append(result.basisRow) }
                trainedSlotsCount += 1

                if _trainFaultAfterModelID == modelID {
                    _trainFaultAfterModelID = nil
                    throw CorpusKitError.invalidConfiguration(
                        "injected training fault after commit: \(modelID)")
                }
            }
            start = end
        }

        // Bump the global basis-generation counter after any successful
        // retrain pass (whether force or first-ingest, counts path or corpus path).
        // This invalidates all existing coverage bitmap bits via generation mismatch
        // — no estate-wide write; backfill lazily re-stamps each row under the new
        // generation. Bump when any slot was (re)trained on either path.
        if trainedSlotsCount > 0 {
            let newGeneration = try await indexState.incrementBasisGeneration()
            if newGeneration == 0 {
                // Wraparound: the 4-bit counter rolled from 15 back to 0.
                // Perform a full sweep to clear stale coverage bits from all rows,
                // then stamp generation=0 as the new baseline.
                try await indexState.resetGenerationSweep()
            }
            currentBasisGeneration = newGeneration
        }

        return (digests, staged)
    }
}
