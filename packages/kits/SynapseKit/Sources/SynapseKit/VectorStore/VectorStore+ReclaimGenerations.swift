// VectorStore+ReclaimGenerations.swift
// Reclaiming superseded generations.

import PersistenceKit

extension VectorStore {

    /// Idempotent, resumable, batched reclaim of superseded generation rows.
    ///
    /// Deletes `vectors` rows whose generation is neither the model's
    /// serving_generation nor its 'building' shadow generation. A shadow the
    /// registry records as 'building' is active whichever process began it, so a
    /// build left by a process that stopped survives a reopen: its rows are never
    /// deleted here and writes keep routing into it. It ends only by
    /// `publishShadowGeneration` or `abandonShadowGeneration`, called by the
    /// re-embed job that owns the build; that job finds it with
    /// `buildingShadowGenerations()`. The rows of an abandoned shadow are deleted
    /// by `abandonShadowGeneration` itself, and any generation it leaves behind
    /// is superseded and deleted here.
    ///
    /// Each model is reclaimed in one storage transaction that reads the
    /// model's registry row and deletes against the keep-set it records, so a
    /// `beginShadowGeneration` that lands during the pass keeps its shadow rows
    /// and its 'building' state.
    ///
    /// Also deletes `hnsw_graph` rows at any other generation and clears
    /// `shadow_state = 'pending-reclaim'` from the registry on unbounded passes.
    ///
    /// Killing mid-reclaim and re-running finishes without error and changes
    /// no query result (serving generation is already the committed value).
    ///
    /// - Parameter batchLimit: When non-nil, delete AT MOST this many superseded
    ///   `vectors` rows per model in this pass and leave 'pending-reclaim' registry
    ///   state intact so a subsequent call resumes. When nil (the default, used by
    ///   the production BETA path), the pass is unbounded: all superseded rows are
    ///   deleted and registry state is fully cleared. The cap exists for incremental
    ///   reclamation in resource-constrained environments and for the reclaim
    ///   resumability test, which manufactures a partial-reclaim state by capping
    ///   the first pass below the superseded row count.
    ///
    /// Implementation: bounded passes use SELECT id … LIMIT n + DELETE WHERE id IN
    /// (those ids), never DELETE … LIMIT, which requires SQLITE_ENABLE_UPDATE_DELETE_LIMIT
    /// and is not available in all SQLite builds.
    ///
    /// - Returns: A summary of rows deleted per model for metrics.
    @discardableResult
    public func reclaimSupersededGenerations(batchLimit: Int? = nil) async throws -> [String: Int] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        // List the registry to find the models to reclaim. The listing only
        // names them: each model's keep-set is read again inside the
        // transaction that deletes its rows (`_reclaimModel`).
        let regRows = try await storage.rowStore.query(
            table: "vector_generations",
            where: .isTrue,
            orderBy: [],
            limit: nil,
            offset: nil
        )

        var summary: [String: Int] = [:]
        for row in regRows {
            guard case let .text(modelID) = row["model_id"] ?? .null else { continue }
            // One transaction per model: the registry read that fixes the
            // keep-set and every delete it drives run in one block. A
            // beginShadowGeneration that lands while the block is open waits
            // for it to end (its registry write cannot join the block), so its
            // shadow either committed before the read, and is kept, or its
            // rows are written after the deletes. A begin that landed after the
            // listing above is therefore never reclaimed as superseded.
            let outcome = try await storage.transaction { [residentRevision] txn in
                try await Self._reclaimModel(modelID, batchLimit: batchLimit, in: txn.rowStore, revision: residentRevision)
            }
            residentRevision.bump()
            // When this pass clears the model's 'pending-reclaim' registry state,
            // drop the cached copy too, but only if the cache still holds it: a
            // begin that ran since the block committed has cached 'building',
            // which stays.
            if outcome.clearedPendingReclaim, shadowStates[modelID] == "pending-reclaim" {
                shadowStates.removeValue(forKey: modelID)
            }
            if outcome.deletedVectors > 0 {
                summary[modelID] = outcome.deletedVectors
            }
        }
        return summary
    }

    /// What `_reclaimModel` did for one model.
    struct ReclaimOutcome: Sendable {
        /// `vectors` rows deleted.
        let deletedVectors: Int
        /// True when the pass cleared the model's 'pending-reclaim' registry state.
        let clearedPendingReclaim: Bool
    }
}
