// VectorStore+PublishShadowGeneration.swift
// Publishing a shadow generation.

import PersistenceKit

extension VectorStore {

    /// Atomically publish the shadow generation for the given model IDs.
    ///
    /// ONE storage transaction flips serving_generation = shadow_generation and
    /// clears shadow_generation / sets shadow_state = 'pending-reclaim' for named
    /// models with a 'building' shadow; other models are skipped. A reader sees
    /// the old set or the new set, never a mixture.
    /// If the transaction does not commit, the old generation continues to serve.
    ///
    /// After the flip commits (and before this method returns): drops resident
    /// float/HNSW structures for the swapped models, deletes hnsw_graph rows of
    /// retired generations, refreshes the binary resident array/indices so the
    /// binary lane serves the new set, rebuilds the HNSW graph from the new
    /// serving rows, and writes hnsw_graph rows tagged with the new serving
    /// generation.
    ///
    /// A rebuild attempt the install guard abandons, because a serving write,
    /// delete or invalidation of the model or another publish flip landed
    /// between its table read and its install, is retried: three attempts in
    /// all, each taking a fresh flip epoch and membership stamp before its
    /// table read (SPEC B-13h). When all three abandon, the swap itself
    /// installs and persists no graph for the model, the exact index answers
    /// its queries, and a later standalone `rebuildHNSWIndex(for:)` or the
    /// model's next swap may still build one. The retry runs here, at swap
    /// time; the query path never rebuilds.
    ///
    /// A crash between flip-commit and graph rebuild leaves a graph whose generation
    /// mismatches serving → treated as absent, exact lane serves correctly.
    public func publishShadowGeneration(modelIDs: [String]) async throws {
        guard !modelIDs.isEmpty else { return }

        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _observeCommittedChangesWithAddresses()
        // Collect the shadow generation for each model before the flip.
        var shadowByModel: [String: Int64] = [:]
        for modelID in modelIDs {
            let sg: Int64?
            if let cached = shadowGenerations[modelID] {
                sg = cached
            } else {
                sg = try await _shadowGeneration(for: modelID)
            }
            guard let sg else {
                // No active shadow — skip this model.
                continue
            }
            shadowByModel[modelID] = sg
        }
        guard !shadowByModel.isEmpty else { return }

        // ONE atomic transaction: serving_gen = shadow_gen, shadow_gen = NULL,
        // shadow_state = 'pending-reclaim'. The flip commits for every model
        // or for none. One transaction block: another task's write waits for
        // it to end instead of joining it, and every write goes through the
        // block's own handle, so the block is atomic on every backend
        // (PERSISTENCEKIT_SPEC B-2a). A read on another connection sees the old
        // set until the commit; a read on this store's SQLite connection can
        // see the uncommitted flip, so while the block is open registry reads
        // on this actor are not cached (see `registryFlipsOpen`) and a
        // rollback leaves no cached trace of the flip.
        registryFlipsOpen += 1
        registryFlipEpoch &+= 1
        residentRevision.bump()
        do {
            try await storage.transaction { [shadowByModel, residentRevision] txn in
                for (modelID, shadowGen) in shadowByModel {
                    _ = try await txn.rowStore.upsert(
                        table: "vector_generations",
                        values: [
                            "model_id":          .text(modelID),
                            "serving_generation":.int(shadowGen),
                            "shadow_generation": .null,
                            "shadow_state":      .text("pending-reclaim")
                        ],
                        conflictColumns: ["model_id"]
                    )
                    residentRevision.bump()
                }
            }
        } catch {
            registryFlipsOpen -= 1
            registryFlipEpoch &+= 1
            residentRevision.bump()
            throw error
        }
        registryFlipsOpen -= 1
        registryFlipEpoch &+= 1
        residentRevision.bump()

        // Flip committed. Update in-memory caches.
        for (modelID, shadowGen) in shadowByModel {
            servingGenerations[modelID] = shadowGen
            shadowGenerations.removeValue(forKey: modelID)
            shadowStates[modelID] = "pending-reclaim"
        }

        // Post-flip: rebuild resident structures from the new serving generation.
        // Crash here leaves a generation-mismatched graph → treated as absent.
        let swappedModelIDs = Array(shadowByModel.keys)

        // Drop stale float/HNSW indices for swapped models. The swap changes
        // each model's serving rows, so the membership bump makes any rebuild
        // or load that read before it abandon its install (SPEC B-13h install
        // guard), alongside the flip epoch.
        for modelID in swappedModelIDs {
            floatIndices.removeValue(forKey: modelID)
            _bumpHNSWMembership(for: modelID)
            hnswIndices.removeValue(forKey: modelID)
        }

        // Delete HNSW graph rows belonging to retired generations (all generations
        // except the new serving generation for each swapped model).
        for (modelID, newServingGen) in shadowByModel {
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .and([
                    .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID)),
                    .not(.eq(Column(table: "hnsw_graph", name: "generation"), .int(newServingGen)))
                ])
            )
        }

        // Rebuild binary resident array from the new serving rows (all models).
        try await _rebuildBinaryIndexFromTable()

        // Rebuild HNSW graph for each swapped model from the new serving float rows.
        // Each attempt stamps the graph with the current serving generation and
        // persists it before returning. The attempts run AFTER the registry flip
        // above, so serving_generation is already the new generation. The first
        // attempt that applies its read ends the model's loop; an abandoned
        // attempt is retried, up to swapHNSWRebuildAttempts in all.
        for modelID in swappedModelIDs {
            for _ in 0..<Self.swapHNSWRebuildAttempts {
                if try await _rebuildHNSWIndexAttempt(for: modelID) == .applied { break }
            }
        }
    }
}
