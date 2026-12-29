// CorpusContentEngine+ReindexWithBudget.swift
// The budgeted reindex that returns a retraining report.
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
    /// `progress`, when given, is called once when training starts, once per
    /// re-embed batch, and once before publish (`CorpusRetrainingProgress`).
    /// It runs on the engine's executor; keep it cheap. The reindex pass gate and
    /// B-30 apply here as in `reindex(now:laneScope:)`: a document-limit or cancellation skip abandons the shadows
    /// this call found, and a thrown error abandons them and any shadow the pass began,
    /// before the call returns or throws. A skip raised during training (a deadline, or a
    /// cancellation seen mid-training, thrown by `trainSlots`) is caught in
    /// `reindexImpl`, which abandons the shadows of every trainable model (found and begun)
    /// and returns a skip report instead of throwing.
    @discardableResult
    public func reindex(
        now: Date, budget: RetrainingBudget, laneScope: LaneScope = .all,
        progress: (@Sendable (CorpusRetrainingProgress) -> Void)? = nil
    ) async throws -> CorpusRetrainingReport {
        await acquireReindexPass()
        defer { releaseReindexPass() }
        // The Find step of CORPUSKIT_SPEC B-30: the first act under the gate, before the admission and cancellation checks.
        let owned = try await ownedBuildingShadows()
        do {
            let admissionLimit = budget.maxDocuments == Int.max
                ? Int.max : budget.maxDocuments + 1
            let ids = try await source.activeContentIDs(limit: admissionLimit)
            let trainableIDs = trainableSlotModelIDs()
            guard ids.count <= budget.maxDocuments else {
                let reason = RetrainingSkipReason.documentLimit(
                    actual: ids.count, limit: budget.maxDocuments)
                try await abandonOwned(owned)
                guard !trainableIDs.isEmpty else {
                    throw CorpusKitError.retrainingSkipped(reason)
                }
                return CorpusRetrainingReport(
                    completedModelIDs: [],
                    skippedModelIDs: Dictionary(uniqueKeysWithValues:
                        trainableIDs.map { ($0, reason) }))
            }
            if let reason = budget.cancellationReason {
                try await abandonOwned(owned)
                guard !trainableIDs.isEmpty else {
                    throw CorpusKitError.retrainingSkipped(reason)
                }
                return CorpusRetrainingReport(
                    completedModelIDs: [],
                    skippedModelIDs: Dictionary(uniqueKeysWithValues:
                        trainableIDs.map { ($0, reason) }))
            }
            return try await reindexImpl(
                now: now, laneScope: laneScope, budget: budget, boundedIDs: ids,
                owned: owned, progress: progress)
        } catch {
            _ = try? await abandonOwned(owned)
            throw error
        }
    }
}
