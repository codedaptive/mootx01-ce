// VectorStore+BeginShadowGeneration.swift
// Opening a shadow generation.

import PersistenceKit

extension VectorStore {

    // MARK: - Shadow-swap API

    /// Begin a shadow generation for the given model IDs.
    ///
    /// For each model: shadow_generation = max(serving, shadow_generation) + 1,
    /// using serving alone when shadow_generation is NULL. The stored shadow
    /// number is a building shadow or the last abandoned number. The registry
    /// row is upserted with shadow_state = 'building'. While a model has
    /// an active shadow, ALL vector writes land tagged with shadow_generation and
    /// bypass all resident structures (resident array, float indices, HNSW).
    /// Models not listed are unaffected.
    ///
    /// Re-entrant begin on a model with a pre-existing 'building' shadow (from
    /// a prior crash or abandoned reindex) DELETES the stale shadow's vectors
    /// and hnsw_graph rows before allocating a new generation. Stale rows must
    /// not persist: reclaim skips 'building' shadows, and these rows are never
    /// at the serving generation, so left in place they would be permanently
    /// unreachable. The new shadow_gen is still max(stale, serving) + 1 so no
    /// generation number is reissued.
    ///
    /// This is the crash-mid-build recovery path.
    ///
    /// - Parameter modelIDs: Models to begin a shadow for.
    /// - Returns: Map from modelID to the allocated shadow generation number.
    @discardableResult
    public func beginShadowGeneration(modelIDs: [String]) async throws -> [String: Int64] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        var result: [String: Int64] = [:]
        for modelID in modelIDs {
            let serving = try await _servingGeneration(for: modelID)
            let existingMax: Int64
            let rows = try await storage.rowStore.query(
                table: "vector_generations",
                where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
                orderBy: [],
                limit: nil,
                offset: nil
            )
            if let row = rows.first, case let .int(sg) = row["shadow_generation"] ?? .null {
                existingMax = max(sg, serving)
                if case .text("building") = row["shadow_state"] ?? .null {
                    // Delete stale building rows for crash recovery. An abandoned
                    // number only reserves its place in the allocation sequence.
                    _ = try await storage.rowStore.delete(
                        table: "vectors",
                        where: .and([
                            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                            .eq(Column(table: "vectors", name: "generation"), .int(sg))
                        ])
                    )
                    residentRevision.bump()
                    _ = try await storage.rowStore.delete(
                        table: "hnsw_graph",
                        where: .and([
                            .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID)),
                            .eq(Column(table: "hnsw_graph", name: "generation"), .int(sg))
                        ])
                    )
                }
            } else {
                existingMax = serving
            }
            let newShadow = existingMax + 1

            // Upsert the registry row.
            _ = try await storage.rowStore.upsert(
                table: "vector_generations",
                values: [
                    "model_id":          .text(modelID),
                    "serving_generation":.int(serving),
                    "shadow_generation": .int(newShadow),
                    "shadow_state":      .text("building")
                ],
                conflictColumns: ["model_id"]
            )

            residentRevision.bump()
            // Update caches.
            servingGenerations[modelID] = serving
            shadowGenerations[modelID] = newShadow
            shadowStates[modelID] = "building"
            shadowEpochs[modelID] = ShadowMutationEpoch(generation: newShadow, identity: shadowAdmission?.nextEpoch() ?? 0)
            shadowPayloadBytes[modelID] = 0
            pendingShadowPayloadBytes[modelID] = [:]
            result[modelID] = newShadow
        }
        return result
    }
}
