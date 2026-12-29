// CorpusContentEngine+FirstIngestTrainIfNeeded.swift
//
// First-ingest auto-train: `firstIngestTrainIfNeeded` trains a trainable slot
// that has no basis yet, taking the reindex pass gate unless the caller holds
// it, and `batchTrainIfNeeded` is the batch drain's entry to it. Growth
// retrains belong to `settleYoungBasisIfGrown`
// (CorpusContentEngine+SettleYoungBasisIfGrown.swift).
//
// Tests: Tests/Integration/CorpusKitIntegrationTests/FirstIngestGateTests.swift.

import Foundation

extension CorpusContentEngine {
    /// First-ingest auto-train: trains a trainable slot that has no persisted
    /// basis, once per estate lifetime. Reached from `prepareIndex` (direct
    /// `indexContent`, `applyChange`, `prepareQueueJob`, and a reindex's own
    /// pass) and, via `batchTrainIfNeeded`, the batch drain. Outside a pass it
    /// waits for the reindex pass gate and checks again once it holds it, since
    /// a pass may have trained the slot meanwhile; with `passHeld` it trains
    /// without the gate, which a held pass would never release to it.
    /// `onlyModelIDs` (a settle's pass) limits it to those slots.
    /// No growth retrain here: `settleYoungBasisIfGrown` owns growth, and its
    /// queue-idle guard keeps it off the mid-batch per-document paths.
    func firstIngestTrainIfNeeded(
        now: Date, passHeld: Bool, onlyModelIDs: Set<String>? = nil
    ) async throws {
        func untrained() -> Bool {
            slots.contains {
                $0.freshBasisBlob != nil && $0.basisDigest == Self.untrainedDigest
                    && onlyModelIDs?.contains($0.provider.modelID) ?? true
            }
        }
        guard untrained() else { return }
        if !passHeld { await acquireReindexPass() }
        defer { if !passHeld { releaseReindexPass() } }
        guard untrained() else { return }
        _ = try await trainSlots(
            now: now, force: false, budget: nil, boundedIDs: nil, stagesBasis: false,
            onlyModelIDs: onlyModelIDs)
    }

    /// First-ingest auto-train for the batch drain path.
    ///
    /// Called from `drainIndexBatch` Phase 0 — ONCE per batch, before any
    /// per-document embed work — so the batch's documents embed under SOME
    /// basis. Growth handling lives in `settleYoungBasisIfGrown` (the
    /// post-ingest settle seam), which runs after ingest commits and
    /// therefore covers the batch's own documents — something a pre-batch
    /// check never could.
    func batchTrainIfNeeded(now: Date) async throws {
        try await firstIngestTrainIfNeeded(now: now, passHeld: false)
    }
}
