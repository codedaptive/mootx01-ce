// CorpusContentEngine+ReindexImpl.swift
// One function of 197 lines; stays whole under the small-files conversion's no-logic-change rule.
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
    /// The reindex proper. `owned` is the building shadows the caller found for the
    /// pass's models (B-30): they are resumed and published, and every other model of
    /// the pass begins a shadow. Once the begin-or-resume step is reached, any exit that
    /// does not publish ends the shadows this function holds (the catch below). An error
    /// raised before that step, such as the progress-total read, leaves no shadow of this
    /// function's own, so the caller ends the owned shadows on it.
    ///
    /// `reembedIDs`, when given, is the set the re-embed pass walks (the settle passes
    /// the indexed IDs); nil walks `boundedIDs`, or the source's active IDs when that is
    /// nil too. Training always reads `boundedIDs` or the active IDs. `onlyModelIDs`, when
    /// given, makes those trainable models the pass's (the settle's young, grown ones):
    /// the others keep their basis and serving generation, and the re-embed writes them,
    /// with that basis into that generation, for a record behind its source or whose
    /// coverage row for the model does not name its current basis, and for every record
    /// when the settle abandoned the model's building shadow (`settleSlotFilter`).
    func reindexImpl(
        now: Date, laneScope: LaneScope,
        budget: RetrainingBudget?, boundedIDs: [CorpusContentID]?,
        owned: [String: Int64],
        reembedIDs: [CorpusContentID]? = nil, onlyModelIDs: Set<String>? = nil,
        progress: (@Sendable (CorpusRetrainingProgress) -> Void)? = nil
    ) async throws -> CorpusRetrainingReport {
        // The pass's trainable model IDs: slots whose provider is a TrainableEmbeddingBasis
        // (RI, LSA), limited to `onlyModelIDs` when given. Their new vectors will be written into a shadow
        // generation and published atomically. Stateless slots are not swapped.
        let trainableModelIDs = trainableSlotModelIDs().filter { onlyModelIDs?.contains($0) ?? true }

        // Deferred-index bracket (beginDeferredIndex / publishResidentIndex): the
        // deferred bracket tracks in-memory resident index updates only; underlying
        // storage writes for non-trainable models are committed as they occur. If
        // reindex fails after beginDeferredIndex, the in-memory binary resident index
        // is stale but storage is consistent — no data is in a permanently invisible
        // state. The next successful reindex's publishResidentIndex call corrects the
        // in-memory state. No explicit "cancelDeferredIndex" operation is available
        // or needed; the stale state is transient and self-correcting.
        // Progress: the model ids under retrain, and the document total the
        // re-embed pass will walk (`reembedIDs` when given, else the bounded set
        // when a budget admitted one).
        let progressModelID = trainableModelIDs.joined(separator: ",")
        let progressTotal: Int
        if let reembedIDs { progressTotal = reembedIDs.count }
        else if let boundedIDs { progressTotal = boundedIDs.count }
        else { progressTotal = try await source.activeContentIDs().count }
        let report: @Sendable (RetrainingPhase, Int) -> Void = { phase, done in
            progress?(CorpusRetrainingProgress(
                phase: phase, modelID: progressModelID, done: done, total: progressTotal))
        }

        // Guard: the span from the begin-or-resume step through the commit point
        // (the publish transaction) is one do/catch. Any throw — during begin, training,
        // the write pass, or publish itself — triggers abandonShadowGeneration and then
        // puts back the serving bases captured here before the error is rethrown. This
        // leaves no vectors at a shadow generation that will never become visible: a
        // building shadow ends only by publish or abandon (CORPUSKIT_SPEC B-30, Abandon;
        // SYNAPSEKIT_SPEC B-16d). The restore is in memory only: training staged the
        // basis rows, so no new basis was persisted.
        //
        // Abort and publish are mutually exclusive by the do/catch shape: publish
        // sits inside the do block, so the catch (abandon and restore) never runs after
        // a successful commit.
        let servingBases = captureServingBases()
        var shadows = owned
        do {
            // B-30 begin or resume. An owned model of the pass resumes its building shadow G:
            // G is emptied here and the rebuilt rows land in it. Every other model of the pass
            // begins a shadow, so the VectorStore routes the subsequent addPayloads calls
            // for all of them into their shadows (the indexWholeContentBatch code does not
            // need to know which models are in shadow). Non-trainable model writes land on
            // the serving generation unchanged (their resident structures continue serving
            // throughout the build).
            let beginModelIDs = trainableModelIDs.filter { owned[$0] == nil }
            if !beginModelIDs.isEmpty {
                shadows.merge(try await vectorStore.beginShadowGeneration(modelIDs: beginModelIDs)) { $1 }
            }
            for modelID in owned.keys.sorted() where trainableModelIDs.contains(modelID) {
                try await vectorStore.replaceModelVectors(modelID: modelID, [])
            }

            // Retrain the pass's trainable slots from scratch — produces the new bases that
            // the subsequent re-embed pass uses. Counts and references commit here; the
            // basis rows are staged and commit only with the publish below. No vector
            // rows are written here.
            report(.training, 0)
            let staged = try await trainSlots(
                now: now, force: true, budget: budget, boundedIDs: boundedIDs,
                stagesBasis: true, onlyModelIDs: onlyModelIDs).staged

            // Bulk-write bracket for non-trainable model writes (stateless
            // slots): defers resident dense-index updates for the O(corpus) pass and
            // publishes once at the end. Trainable-model writes bypass resident structures
            // by VectorStore shadow-write contract (shadow rows never enter the binary lane,
            // float indices, or HNSW structures during the build phase).
            try await vectorStore.beginDeferredIndex()

            let ids: [CorpusContentID]
            if let reembedIDs { ids = reembedIDs }
            else if let boundedIDs { ids = boundedIDs }
            else { ids = try await source.activeContentIDs() }
            if case .wholeContent = configuration.indexUnit {
                // Bulk re-embed: the whole-estate pass walks the ids in large
                // chunks (`reembedChunkSize`, which bounds the prepared-result
                // memory and the task admission of one chunk). Each chunk is
                // embedded across all cores and then written
                // `writeTransactionRecords` records per transaction (BM25,
                // vectors, coverage, checkpoints), in input order, so a
                // record's checkpoint advances only together with its vectors. The pass runs inside the storage's bulk-write
                // bracket: the log is checkpointed once per bulk bound
                // (`SQLiteConnection.bulkWriteWALPages`) and restarted, so it
                // never grows with the whole pass, and truncated when the pass
                // ends, instead of every commit paying a checkpoint and its
                // fsync. The estate is
                // rebuilding for the whole pass and makes no serving promise;
                // the pass's trainable models' rows go to the shadow generation and
                // only the publish transaction below makes them visible.
                let chunkSize = reembedChunkSize
                let progressReport = report
                let reembedIDs = ids
                let reembedNow = now
                let reembedLanes = laneScope
                try await storage.withBulkWrites {
                    var done = 0
                    for chunk in reembedIDs.chunked(into: chunkSize) {
                        _ = try await self.indexWholeContentBatch(
                            ids: chunk, now: reembedNow, parallelism: nil,
                            slotScope: .all, laneScope: reembedLanes, force: true,
                            onlyModelIDs: onlyModelIDs)
                        done += chunk.count
                        progressReport(.reEmbedding, done)
                    }
                }
            } else {
                // Standalone passage mode: always full-lane (LaneScope.all).
                // Dense-only partial reindex is available on the wholeContent path only.
                var done = 0
                for id in ids {
                    defer {
                        done += 1
                        if done % 500 == 0 { report(.reEmbedding, done) }
                    }
                    guard let record = try await source.record(for: id) else {
                        try await clearDerivedState(id: id, now: now)
                        continue
                    }
                    if let checkpoint = try await prepareIndex(
                        record: record, appliedCursor: nil, force: true, now: now,
                        slotScope: .all, passHeld: true, onlyModelIDs: onlyModelIDs
                    ) {
                        try await indexState.advance(checkpoint)
                    }
                }
            }

            if _reindexKillBeforePublish {
                _reindexKillBeforePublish = false
                return CorpusRetrainingReport(completedModelIDs: [])
            }
            try await _beforeReindexPublish?()

            // Atomic publish for trainable models: one shadow mutation transaction
            // checks that each model still holds the building shadow this pass began or
            // resumed (and refuses otherwise), moves its `vector_generations` entry from
            // that shadow to serving with shadow_state 'pending-reclaim', and writes the
            // staged basis rows. A reader, or a reopened engine, sees the old basis with
            // the old vectors or the new basis with the new vectors, never a mixture.
            // Publish marks no vector row; a separate idempotent, resumable duty deletes
            // the old generation's rows. It is not called here.
            if !trainableModelIDs.isEmpty {
                report(.publishing, progressTotal)
                try await publishReindexedBases(
                    modelIDs: trainableModelIDs, shadows: shadows, staged: staged)
            }
        } catch CorpusKitError.retrainingSkipped(let reason) {
            // The skip report is returned only when this abandon succeeds. A failing abandon
            // throws its own error instead, so a shadow it could not end is never reported as
            // a clean skip (B-30). The calling reindex retries the owned shadows with try? and
            // rethrows this error. The serving bases are put back either way.
            defer { restoreServingBases(servingBases) }
            if !trainableModelIDs.isEmpty {
                _ = try await vectorStore.abandonShadowGeneration(modelIDs: trainableModelIDs)
            }
            return CorpusRetrainingReport(
                completedModelIDs: [],
                skippedModelIDs: Dictionary(uniqueKeysWithValues:
                    trainableModelIDs.map { ($0, reason) }))
        } catch {
            // Attempt to abort before rethrowing: on success, delete shadow vector and graph rows
            // and retain the shadow number as 'abandoned'. abandonShadowGeneration
            // is idempotent — calling it when no shadow is open is a safe no-op.
            // try? discards any error from the abort itself; the ORIGINAL error is what
            // the caller needs to see. The serving bases captured before training are
            // then put back in memory.
            if !trainableModelIDs.isEmpty {
                _ = try? await vectorStore.abandonShadowGeneration(modelIDs: trainableModelIDs)
            }
            restoreServingBases(servingBases)
            throw error
        }

        // Past the commit point: a failure from here on neither abandons nor restores.
        // Publish the deferred resident index (the binary lane, MIH + brute-force, gets
        // its one bulk rebuild here, the published models' new serving rows included),
        // then rebuild each published model's HNSW graph from its new serving rows.
        try await vectorStore.publishResidentIndex()
        for modelID in trainableModelIDs {
            try await vectorStore.rebuildHNSWIndex(for: modelID)
        }

        try await providerConfigurationStore.markCurrent(
            providerGenerationToken(), now: now)
        return CorpusRetrainingReport(
            completedModelIDs: trainableModelIDs.sorted())
    }
}
