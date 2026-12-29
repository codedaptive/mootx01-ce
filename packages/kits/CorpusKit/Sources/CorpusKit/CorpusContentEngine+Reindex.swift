// CorpusContentEngine+Reindex.swift
// Full retrain and re-index without a serving gap, and its shadow ownership helpers.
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
    /// Retrain every trainable slot from scratch on the full active corpus
    /// and re-index every active content row without a serving gap.
    ///
    /// The operation is a shadow swap: trainable slots (RI, LSA)
    /// write new vectors into a shadow generation that is invisible to queries
    /// until the atomic publish at the end. The serving generation remains
    /// readable throughout the build. Training commits the new counts but not
    /// the new basis rows: the publish is one shadow mutation transaction that
    /// flips each trainable model's serving generation to its shadow and writes
    /// the new basis rows, so a kill before it leaves the old basis persisted
    /// with the old generation serving. The publish refuses, and the reindex
    /// fails, when a model no longer holds the building shadow this reindex
    /// began or resumed. After the commit the resident index is published and
    /// each trainable model's HNSW graph is rebuilt from its new serving rows.
    /// Non-trainable slots (stateless) write directly to the serving
    /// generation; the deferred-index bracket batches their resident-index
    /// updates.
    ///
    /// One reindex pass runs at a time: a reindex first waits, in arrival order,
    /// for a running pass (another reindex, or a settle's) to end
    /// (CorpusContentEngine+ReindexPassGate.swift), and holds the gate until its
    /// own owned shadows end.
    ///
    /// B-30 (CORPUSKIT_SPEC B-30, an owning job ends every building shadow it owns):
    /// the first act under the gate is to find the building shadow of each trainable model
    /// (`buildingShadowGenerations()`). A model with one resumes that generation G: G
    /// is emptied, the rebuilt rows are written into it, and it is published, so the
    /// serving generation becomes G rather than G + 1. A model without one begins a new
    /// shadow. A shadow of a model no slot owns is never read. Every exit that
    /// does not publish (a budget or document-limit skip, a cancellation, or a thrown
    /// error) attempts to abandon the shadows this reindex found or began: a successful
    /// abandon deletes their vector and graph rows and retains their number as 'abandoned'.
    /// The original error is always rethrown, and the old serving generation
    /// keeps serving. Once training has run, such an exit also puts back each trainable
    /// slot's in-memory provider and basis digest from before training, so the engine
    /// keeps embedding queries with the basis that matches the serving vectors.
    ///
    /// `rebuildAfterPhysicalRemoval` calls this method and rides the swap
    /// unchanged — its caller clears derived state and resets the in-memory
    /// accumulators before calling reindex, so the shadow-swap path is
    /// transparent to it.
    ///
    /// - Parameters:
    ///   - now: Caller-supplied operation timestamp for estate and index writes;
    ///     wall-clock reads timestamp metric samples, not estate or index data.
    ///   - laneScope: Which derived lanes to write. Defaults to `.all`. Pass `.dense`
    ///     for basis-only retrains where BM25 IDF weights and binary fingerprints are
    ///     unchanged — this skips the BM25 write and binary rows, embedding only the
    ///     float-vector lane. Mirrors `recomposeDenseFloat` but applied corpus-wide.
    public func reindex(now: Date, laneScope: LaneScope = .all) async throws {
        await acquireReindexPass()
        defer { releaseReindexPass() }
        // The Find step of CORPUSKIT_SPEC B-30: the first act under the gate.
        let owned = try await ownedBuildingShadows()
        do {
            _ = try await reindexImpl(now: now, laneScope: laneScope, budget: nil,
                                      boundedIDs: nil, owned: owned)
        } catch {
            _ = try? await abandonOwned(owned)
            throw error
        }
    }

    /// The model IDs of the trainable slots (RI, LSA): the models a reindex retrains,
    /// and the models whose building shadows the reindex owns.
    func trainableSlotModelIDs() -> [String] {
        slots.filter { $0.provider is (any TrainableEmbeddingBasis) }
            .map { $0.provider.modelID }
    }

    /// The Find step of CORPUSKIT_SPEC B-30 for the reindex owners: the building shadow of
    /// each trainable slot model, read before any budget, cohort or cancellation check.
    /// A building shadow of any other model belongs to another owner and is never returned here.
    func ownedBuildingShadows() async throws -> [String: Int64] {
        let trainable = Set(trainableSlotModelIDs())
        return try await vectorStore.buildingShadowGenerations()
            .filter { trainable.contains($0.key) }
    }

    /// Ends the owned building shadows that a reindex found but will not publish. A
    /// model with no building shadow is a no-op, so the call is safe on every exit.
    func abandonOwned(_ owned: [String: Int64]) async throws {
        guard !owned.isEmpty else { return }
        _ = try await vectorStore.abandonShadowGeneration(modelIDs: owned.keys.sorted())
    }
}
