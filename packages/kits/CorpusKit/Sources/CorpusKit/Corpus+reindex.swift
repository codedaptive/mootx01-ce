// Corpus+reindex.swift
//
// `reindex(now:budget:)`: the explicit retrain trigger within a work budget.
// One function of 291 lines; it stays whole under the small-files conversion's
// no-logic-change rule. `reindex(now:)` is in Corpus+reindexNow.swift.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

extension Corpus {
    /// Retrain within an explicit work budget. Each provider trains on a fresh
    /// instance; a skipped provider is never installed or persisted, so its
    /// previously serving model remains intact.
    @discardableResult
    public func reindex(
        now: Date, budget: RetrainingBudget
    ) async throws -> CorpusRetrainingReport {
        var completedModelIDs: [String] = []
        var skippedModelIDs: [String: RetrainingSkipReason] = [:]
        // Reader admission holds even if this idempotent cleanup fails.
        try await reconcileErasureDerivedState()
        // Reset the per-pass decision seam before any path is chosen.
        _trainingPathDecisions.removeAll()

        // Active chunks only: a source cleared by `remove(sourceID:)` must NOT be
        // re-embedded back into recall by a (possibly auto-triggered) reindex.
        let chunks: [Chunk]
        if budget.maxDocuments == Int.max {
            chunks = try await activeChunks()
        } else {
            let removed = try await removedSourceStore.removedIDs()
            chunks = try await bundleStore.activeChunks(
                limit: budget.maxDocuments + 1, excludingSourceIDs: removed)
        }

        // Phase logging throughout: on a large corpus this call runs for tens of minutes (full basis
        // retrain + full re-embed). Without log lines that is indistinguishable from a hang.
        corpusLog.info(
            "reindex: start — \(chunks.count, privacy: .public) active chunks, \(self.slots.count, privacy: .public) provider slots")

        // Phase 1 — train every trainable slot. A slot meets the counts-path
        // guard when finalizeFromCounts == true AND countsDeltaFoldSafe == true
        // AND the population guard passes; such a slot is handled serially here
        // from the persisted counts snapshot — NO corpus text paged. Neither
        // default provider opts in (RI: float accumulation is order-sensitive;
        // LSA: the counts blob holds no TF rows), so every slot goes to a
        // concurrent task group (corpus path): trainOnCorpus over all chunk texts.
        //
        // The task group is concurrent because LSA's SVD dominates wall time;
        // running slots in parallel prevents waiting ΣT(train) on one core.
        let texts = chunks.map(\.text)
        // Slots that did NOT take the counts path go to the corpus-path task group.
        var trainInputs: [(index: Int, blob: Data, fresh: any TrainableEmbeddingBasis)] = []

        for index in slots.indices {
            guard let blob = slots[index].freshBasisBlob,
                  let fresh = slots[index].provider as? any TrainableEmbeddingBasis
            else { continue }
            let modelID = slots[index].provider.modelID
            let modelVersion = slots[index].provider.modelVersion

            // Probe capability and fold-safety on a fresh (throwaway) instance.
            let probe = try fresh.reconstructBasis(from: blob)
            guard let probeTrainable = probe as? any TrainableEmbeddingBasis else {
                _trainingPathDecisions[modelID] = .corpus(.notCountsCapable)
                trainInputs.append((index, blob, fresh))
                continue
            }
            let capable = probeTrainable.finalizeFromCounts()
            // countsDeltaFoldSafe == false for RI: float accumulation is
            // order-sensitive, so the live fold order (ingest arrival) cannot be
            // proven equal to activeChunks() order. RI standalone stays corpus path.
            let foldSafe = fresh.countsDeltaFoldSafe

            guard capable else {
                // LSA: finalizeFromCounts() == false; corpus re-tokenize required.
                _trainingPathDecisions[modelID] = .corpus(.notCountsCapable)
                trainInputs.append((index, blob, fresh))
                continue
            }
            guard foldSafe else {
                // Standalone RI rejection: the live accumulator folds counts in
                // ingest-arrival order; a from-scratch train would fold in
                // activeChunks() order. RI is float-order-sensitive, so the two
                // fold sequences cannot be proven equal. This is NOT a pending-delta
                // issue (no delta exists in standalone) — it is a fold-order
                // provenance issue: we cannot verify the maintained counts match
                // what a canonical from-scratch train would produce.
                _trainingPathDecisions[modelID] = .corpus(.foldOrderProvenanceUnknown)
                trainInputs.append((index, blob, fresh))
                continue
            }

            // Population guard.
            // LHS: slots[index].countsDocumentCount, monotonic, incremented by +=chunks.count per
            //   ingest fold (foldChunksIntoCounts); restored across reopen from the persisted row
            //   (persistMaintainedCounts).
            // RHS: chunks.count, where activeChunks() excludes removed sources.
            // These are DIFFERENT populations whose every divergence is reject-safe:
            //   - removed-after-fold: LHS > RHS → corpus path (correct: removed content
            //     was in the counts but is not in activeChunks)
            //   - removed-then-reingested: LHS > RHS → corpus path (count doubled on
            //     the re-ingest fold).
            // Do NOT describe them as the same population — they are not; every
            // divergence drives LHS > RHS and the corpus path heals correctly.
            guard slots[index].countsDocumentCount == chunks.count else {
                _trainingPathDecisions[modelID] = .corpus(.populationMismatch)
                trainInputs.append((index, blob, fresh))
                continue
            }

            // Counts path eligible — a counts-capable slot whose population guard passed.
            // Flush live accumulators to storage BEFORE restoring so the store reflects
            // the latest state (including any ingest folds since the last batch persist).
            corpusLog.info(
                "reindex: counts path for \(modelID, privacy: .public) — population consistent")
            try await persistMaintainedCounts(now: now)

            // Reconstruct a fresh instance and restore from the store. The store
            // prefers v4 integer-keyed term rows and falls back to the legacy blob —
            // the same decision as the on-open restore path, exercising v4 rows
            // end-to-end.
            let countsFresh = try fresh.reconstructBasis(from: blob)
            guard let countsTrainable = countsFresh as? any TrainableEmbeddingBasis else {
                _trainingPathDecisions[modelID] = .corpus(.notCountsCapable)
                trainInputs.append((index, blob, fresh))
                continue
            }
            let restoredFromCounts = try await countsStore.restoreCounts(
                into: countsTrainable, modelID: modelID, modelVersion: modelVersion)
            guard restoredFromCounts else {
                // false means either the counts row was deleted between the flush above
                // and this restore, or the row carries the migration invalidation sentinel
                // (an empty blob written by `mootx01 upgrade` to signal "rebuild from zero").
                // Either way the counts path cannot proceed — fall back to the corpus path
                // so the provider retrains from scratch on the full corpus.
                _trainingPathDecisions[modelID] = .corpus(.noCountsRow)
                trainInputs.append((index, blob, fresh))
                continue
            }

            guard countsTrainable.finalizeFromCounts() else {
                // Defensive: guaranteed by the probe above; treat false as
                // notCountsCapable to avoid serving a partially-finalized basis.
                _trainingPathDecisions[modelID] = .corpus(.notCountsCapable)
                trainInputs.append((index, blob, fresh))
                continue
            }

            // Install the counts-path provider and persist the basis. trainedChunkCount
            // anchors the population guard on the NEXT reindex call.
            slots[index].provider = countsFresh
            try await basisStore.upsert(PersistedBasis(
                modelID: modelID, modelVersion: modelVersion,
                basis: countsTrainable.serializeBasis(),
                trainedAt: now, trainedChunkCount: chunks.count))
            _trainingPathDecisions[modelID] = .countsRestore
            completedModelIDs.append(modelID)
            corpusLog.info(
                "reindex: counts path complete for \(modelID, privacy: .public)")
        }

        if !trainInputs.isEmpty {
            corpusLog.info(
                "reindex: training \(trainInputs.count, privacy: .public) corpus-path slots concurrently over \(texts.count, privacy: .public) texts")
            let attempts: [(Int, any EmbeddingProvider, RetrainingOutcome)] =
                try await withThrowingTaskGroup(
                    of: (Int, any EmbeddingProvider, RetrainingOutcome).self
                ) { group in
                    for input in trainInputs {
                        group.addTask {
                            // Reconstruct a fresh untrained provider from the
                            // empty-basis blob and train it from scratch —
                            // trainOnCorpus is additive, so training fresh (not in
                            // place) is required. See ProviderSlot.freshBasisBlob.
                            let provider = try input.fresh.reconstructBasis(from: input.blob)
                            guard let trainable = provider as? any TrainableEmbeddingBasis else {
                                throw CorpusKitError.notTrainable(
                                    "reconstructed provider is not trainable — basis seam invariant violated")
                            }
                            let outcome = trainable.trainOnCorpus(texts: texts, budget: budget)
                            if outcome == .completed {
                                corpusLog.info(
                                    "reindex: trained \(provider.modelID, privacy: .public)")
                            }
                            return (input.index, provider, outcome)
                        }
                    }
                    var out: [(Int, any EmbeddingProvider, RetrainingOutcome)] = []
                    for try await result in group { out.append(result) }
                    return out
                }
            let trained = attempts.compactMap { attempt
                -> (Int, any EmbeddingProvider)? in
                let (index, provider, outcome) = attempt
                if case .skipped(let reason) = outcome {
                    skippedModelIDs[provider.modelID] = reason
                    return nil
                }
                completedModelIDs.append(provider.modelID)
                return (index, provider)
            }
            // Install + persist serially on the actor (cheap; the compute is done).
            for (index, provider) in trained.sorted(by: { $0.0 < $1.0 }) {
                guard let trainable = provider as? any TrainableEmbeddingBasis else { continue }
                slots[index].provider = provider
                try await basisStore.upsert(PersistedBasis(
                    modelID: provider.modelID,
                    modelVersion: provider.modelVersion,
                    basis: trainable.serializeBasis(),
                    trainedAt: now,
                    trainedChunkCount: chunks.count
                ))
                // Heal (design doc §2 "delete/mutate re-applies"): rebuild a FRESH
                // counts accumulator by folding the SAME texts in the SAME order as
                // trainOnCorpus just used. This replaces the slot accumulator with an
                // exact snapshot matching the just-published basis so that on the next
                // reindex call the population guard sees countsDocumentCount == chunks.count
                // (when no sources changed) and the counts path is eligible again.
                //
                // Uses the freshBasisBlob (empty factory) not the trained blob so the
                // healed accumulator must begin empty.
                if let freshBlob = slots[index].freshBasisBlob,
                   let healed = try trainable.reconstructBasis(from: freshBlob)
                     as? any TrainableEmbeddingBasis
                {
                    for text in texts { healed.addToCounts(text: text) }
                    slots[index].countsAccumulator = healed
                    slots[index].countsDocumentCount = chunks.count
                }
            }
            corpusLog.info("reindex: corpus-path training complete — bases persisted")
        }

        // Phase 2 — re-embed every TRAINABLE slot's chunks under the just-retrained
        // provider. Non-trainable providers (deterministic, NL) skip re-embedding:
        // their vectors are item-local and invariant to basis retraining — the same
        // embedding function applied to the same text always produces the same vector
        // regardless of which distributional basis the trainable slots carry. Serial
        // per slot: each re-embed already fans its embed compute across all cores and
        // funnels one bulk single-writer transaction.
        //
        // NON-TRAINABLE CLEANUP: although non-trainable slots skip re-embedding,
        // they MUST still prune vector rows that belong to removed sources. The
        // estate's deleted-content contract (no removed content is retrievable through
        // any derived structure) applies to every slot regardless of trainability.
        // Trainable slots satisfy this contract through replaceModelVectors, which
        // rebuilds the vector set from activeChunks() only. Non-trainable slots have
        // no such replacement step, so explicit cleanup is required here.
        //
        // The chunk ID inventory is computed ONCE outside the slot loop — it is a
        // storage scan and there may be several non-trainable slots. The scan is
        // skipped entirely when all slots are trainable (common case pays nothing).
        let hasNonTrainableSlot = slots.contains { $0.freshBasisBlob == nil }
        let removedSourceChunkIDs: [String]
        if hasNonTrainableSlot {
            let removedIDs = try await removedSourceStore.removedIDs()
            var chunkIDs: [String] = []
            for sourceID in removedIDs {
                let sourceChunks = try await bundleStore.chunksForSource(sourceID)
                chunkIDs.append(contentsOf: sourceChunks.map { $0.id.uuidString })
            }
            removedSourceChunkIDs = chunkIDs
        } else {
            removedSourceChunkIDs = []
        }

        for index in slots.indices {
            if skippedModelIDs[slots[index].provider.modelID] != nil { continue }
            // Non-trainable providers: vectors are item-local and basis-invariant,
            // so re-embedding them on reindex would reproduce the same vectors
            // (wasted work). Stale vectors for removed sources are still pruned
            // to satisfy the deleted-content contract.
            guard slots[index].freshBasisBlob != nil else {
                let modelID = slots[index].provider.modelID
                var pruned = 0
                for chunkID in removedSourceChunkIDs {
                    try await vectorStore.deleteAllVectors(itemID: chunkID, modelID: modelID)
                    pruned += 1
                }
                corpusLog.info(
                    "reindex: slot \(modelID, privacy: .public) — basis-invariant, no re-embed needed; pruned \(pruned, privacy: .public) stale vector candidate(s) from removed sources")
                continue
            }
            corpusLog.info(
                "reindex: re-embedding \(chunks.count, privacy: .public) chunks under \(self.slots[index].provider.modelID, privacy: .public) (slot \(index + 1, privacy: .public)/\(self.slots.count, privacy: .public))")
            try await reembedChunks(slotIndex: index, chunks, now: now)
        }

        // Persist the maintained counts + growth anchors after the refresh. The
        // accumulators were kept current by the ingest fold path; persisting here
        // re-anchors the growth trigger to the just-reindexed state.
        try await persistMaintainedCounts(now: now)

        // The serving basis stays resident in RAM; there is no on-demand reconstruction
        // from BasisStore. The reindex path does not call releaseBasis(): clearing the
        // live vocab would make later embeds return Engram.zero until the next full
        // reindex or process restart.

        corpusLog.info(
            "reindex: complete — \(chunks.count, privacy: .public) chunks re-embedded across \(self.slots.count, privacy: .public) slots")
        return CorpusRetrainingReport(
            completedModelIDs: completedModelIDs.sorted(),
            skippedModelIDs: skippedModelIDs)
    }
}
