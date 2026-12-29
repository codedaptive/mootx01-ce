// CorpusContentEngine+TrainTrainableSlots.swift
//
// The public training entry, `trainTrainableSlots`: it waits for the reindex
// pass gate in arrival order and runs the training pass, `trainSlots`
// (CorpusContentEngine+TrainSlotsBody.swift; its training types are in
// CorpusContentEngine+ProviderTrainingJobs.swift).
//
// Tests: Tests/CorpusKitTests/CountsRestoreMissRetrainTests.swift,
// CorpusContentEngineTests.swift and
// Tests/Integration/CorpusKitIntegrationTests/TrainSettleGateTests.swift.

import Foundation

extension CorpusContentEngine {
    /// Stream-train every trainable slot that lacks a CURRENT basis or
    /// restorable counts (or every trainable slot when `force` is true), with
    /// bounded provider-level parallel compute and deterministic slot-order
    /// publication.
    ///
    /// A non-forced call skips a slot only when it holds an established basis
    /// (digest set and basis row present) and its counts restore would not
    /// miss. An untrained slot or an absent basis row trains as
    /// `.corpus(.firstTrain)`; an established slot whose counts row is absent,
    /// holds the invalidation sentinel, or carries a stale codec frame retrains
    /// as `.corpus(.noCountsRow)`, forced or not.
    ///
    /// Waits, in arrival order, while a reindex or young-basis settle pass
    /// holds the reindex pass gate, so a direct train never runs inside a
    /// pass (the gate never throws); code inside a held pass calls `trainSlots`.
    ///
    /// Crash safety per provider: accumulation and finalization are in-memory
    /// only, so a crash loses nothing durable and the resumed run retrains
    /// that provider from zero. The commit is ONE atomic transaction writing
    /// the basis AND its training-corpus counts (the pair that must agree),
    /// after which the slot serves the new generation and its digest is
    /// returned; providers already committed are skipped on resume (their
    /// digest is current and their counts restore). Texts stream in pages of
    /// `trainingPageSize`; per-provider accumulator state is vocabulary-scale.
    ///
    /// - Returns: modelID → basis digest for every trainable slot (newly
    ///   trained and already-current alike).
    @discardableResult
    public func trainTrainableSlots(
        now: Date, force: Bool = false,
        budget: RetrainingBudget? = nil,
        boundedIDs: [CorpusContentID]? = nil
    ) async throws -> [String: String] {
        await acquireReindexPass()
        defer { releaseReindexPass() }
        return try await trainSlots(
            now: now, force: force, budget: budget, boundedIDs: boundedIDs,
            stagesBasis: false).digests
    }
}
