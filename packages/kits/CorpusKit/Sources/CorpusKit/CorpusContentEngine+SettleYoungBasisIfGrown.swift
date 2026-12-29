// CorpusContentEngine+SettleYoungBasisIfGrown.swift
//
// The post-ingest young-basis settle: `settleYoungBasisIfGrown` retrains the
// young bases once the indexed corpus has grown, through the reindex pass,
// when the queue is idle and no other pass holds the reindex pass gate. The
// slots it retrains come from `youngGrownModelIDs`
// (CorpusContentEngine+YoungGrownModelIDs.swift).
//
// Tests: Tests/Integration/CorpusKitIntegrationTests/ReindexPassGateTests.swift
// and SettleGateRecheckTests.swift.

import Foundation

extension CorpusContentEngine {
    /// Post-ingest settle: retrains the young bases when the indexed corpus has
    /// grown and no other reindex pass is running, publishing them with a new
    /// serving generation; a stable slot is left as it is. It asks
    /// `youngGrownModelIDs()` before the gate and again once it holds it, and
    /// returns without a pass if no retrain is owed any more. True when it retrained.
    ///
    /// Post-ingest young-basis settle: while a trainable basis is YOUNG
    /// (trainedChunkCount < `perDocAutoRetrainStableChunkThreshold`), ANY
    /// indexed-corpus growth retrains the basis from scratch and re-embeds
    /// every indexed record under it — so queries after ingest just work,
    /// matching how the named production providers behave (their
    /// vocabularies are corpus-independent). At/after the stable threshold
    /// only an explicit `reindex` retrains.
    ///
    /// The retrain runs the reindex pass: the retrained models' new vectors
    /// go to a shadow generation, and the new basis commits only in the
    /// publish transaction that makes that shadow the serving generation. A
    /// settle killed before that commit leaves the old basis and the old
    /// vectors serving and the growth still owed, so the next settle redoes
    /// it (resuming the shadow it left building, CORPUSKIT_SPEC B-30). While
    /// another reindex pass runs, the settle does not retrain and the growth
    /// stays owed the same way (CorpusContentEngine+ReindexPassGate.swift).
    ///
    /// Deterministic (a pure function of the indexed corpus), bounded (a
    /// young basis means < 50 trained chunks; the threshold caps how long the
    /// corpus stays young), and idempotent (no growth → no work).
    @discardableResult
    func settleYoungBasisIfGrown(
        now: Date, requireIdleInFlight: Bool
    ) async throws -> Bool {
        // Queue guard — see the doc-comment. `ingestQueueDepth` is (0, 0)
        // when no queue is mounted.
        let depth = try await ingestQueueDepth()
        if depth.pending > 0 || (requireIdleInFlight && depth.inFlight > 0) {
            return false
        }

        guard try await !youngGrownModelIDs().isEmpty else { return false }
        if let hook = _beforeSettleGate { await hook() }
        // A reindex pass already running (a reindex, or another settle) holds
        // the gate: the settle does not wait for it and does not retrain, so
        // the growth stays owed and the next settle redoes it.
        guard tryAcquireReindexPass() else { return false }
        defer { releaseReindexPass() }
        // The decision's reads await other actors, so a whole pass may have
        // run while this settle was suspended and made the basis stable or
        // caught it up; a stable basis is for an explicit reindex only. The
        // decision is checked again here, holding the gate, where no pass
        // can run until this one ends; this answer names the slots retrained.
        let modelIDs = try await youngGrownModelIDs()
        guard !modelIDs.isEmpty else { return false }
        // The reindex pass, as `reindex(now:laneScope:)` runs it, for those
        // slots only: the B-30 Find step first, so a shadow a killed reindex or
        // settle left building is resumed. Training reads the source's active
        // IDs; the re-embed pass walks the indexed IDs, so a record the source
        // no longer has gets its derived state cleared.
        // The settle owns every trainable model's building shadow (B-30). One
        // outside the pass ends first: the store routes a model's writes to its
        // building shadow, so it would take the stable vectors of a record
        // the pass writes for that model and then end unpublished. A record
        // ingested while that shadow was building has its vector only there,
        // yet a coverage row at the model's current digest, so the pass reads
        // no coverage for such a model and writes it for every record
        // (`settleAbandonedModelIDs`).
        let pass = Set(modelIDs)
        let found = try await ownedBuildingShadows()
        let abandoned = found.filter { !pass.contains($0.key) }
        try await abandonOwned(abandoned)
        settleAbandonedModelIDs = Set(abandoned.keys)
        defer { settleAbandonedModelIDs = [] }
        let owned = found.filter { pass.contains($0.key) }
        let killed = _reindexKillBeforePublish
        let report: CorpusRetrainingReport
        do {
            report = try await reindexImpl(
                now: now, laneScope: .all, budget: nil, boundedIDs: nil,
                owned: owned, reembedIDs: try await indexedContentIDs(), onlyModelIDs: pass)
        } catch {
            _ = try? await abandonOwned(owned)
            throw error
        }
        // A shadow of the pass's models that it did not publish ends here. The
        // kill seam leaves them building.
        if !killed {
            try await abandonOwned(owned.filter { !report.completedModelIDs.contains($0.key) })
        }
        return true
    }
}
