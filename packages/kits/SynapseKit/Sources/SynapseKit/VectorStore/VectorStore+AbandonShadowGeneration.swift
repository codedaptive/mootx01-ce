// VectorStore+AbandonShadowGeneration.swift
// Abandoning a shadow generation.

import PersistenceKit

extension VectorStore {

    /// Abort a 'building' shadow generation for the given model IDs.
    ///
    /// This is the abort half of the shadow lifecycle. Every shadow MUST end via
    /// either `publishShadowGeneration` (success path) or `abandonShadowGeneration`
    /// (failure path). A shadow left in 'building' by a process that stopped stays
    /// active after a reopen and is never deleted by `reclaimSupersededGenerations`.
    /// The re-embed job that owns it finds it with `buildingShadowGenerations()`
    /// and resumes it (publish) or ends it here; the next `beginShadowGeneration`
    /// for that model also abandons it before allocating a new generation.
    ///
    /// For each model ID:
    ///   - If shadow_state is not 'building', or shadow_generation is NULL, the
    ///     model is a no-op. Skip it. This makes the call idempotent.
    ///   - Delete every `vectors` row with that model_id AND generation equal to
    ///     the shadow generation. Serving-generation rows are NEVER deleted.
    ///   - Delete every `hnsw_graph` row with that model_id AND the same shadow
    ///     generation.
    ///   - Upsert the registry row as (serving, N, 'abandoned'), where N is the
    ///     shadow generation, leaving serving_generation unchanged. Keeping N
    ///     prevents begin from reissuing it (S-288).
    ///   - Clear the model's entries from shadowGenerations, shadowStates,
    ///     shadowPayloadBytes, and pendingShadowPayloadBytes.
    ///
    /// Calling this method twice is safe: the second call finds no 'building'
    /// shadow and returns an empty map without deleting anything.
    ///
    /// - Parameter modelIDs: Models whose in-progress shadow should be aborted.
    /// - Returns: Map from modelID to the count of vectors rows deleted.
    @discardableResult
    public func abandonShadowGeneration(modelIDs: [String]) async throws -> [String: Int] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        try await _recordCommitAddressesIfObserving()
        var result: [String: Int] = [:]
        for modelID in modelIDs {
            // Fetch the registry row directly (bypass the read-through cache so
            // we see the actual persisted state, not a cached 'building' entry
            // from a previous beginShadowGeneration call in this session).
            let rows = try await storage.rowStore.query(
                table: "vector_generations",
                where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
                orderBy: [],
                limit: 1,
                offset: nil
            )
            guard let row = rows.first,
                  case let .int(shadowGen) = row["shadow_generation"] ?? .null,
                  case let .text(state) = row["shadow_state"] ?? .null,
                  state == "building" else {
                // No 'building' shadow — nothing to abort.
                continue
            }
            let serving: Int64
            if case let .int(sg) = row["serving_generation"] ?? .null {
                serving = sg
            } else {
                serving = 0
            }

            // Delete the shadow generation's vectors rows. Serving rows are safe:
            // the predicate requires generation == shadowGen, which is > serving.
            let deletedVectors = try await storage.rowStore.delete(
                table: "vectors",
                where: .and([
                    .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "vectors", name: "generation"), .int(shadowGen))
                ])
            )

            residentRevision.bump()
            // Delete the shadow generation's hnsw_graph rows.
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .and([
                    .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "hnsw_graph", name: "generation"), .int(shadowGen))
                ])
            )

            // Keep the abandoned number reserved without changing serving_generation.
            _ = try await storage.rowStore.upsert(
                table: "vector_generations",
                values: [
                    "model_id":          .text(modelID),
                    "serving_generation":.int(serving),
                    "shadow_generation": .int(shadowGen),
                    "shadow_state":      .text("abandoned")
                ],
                conflictColumns: ["model_id"]
            )

            residentRevision.bump()
            // Clear in-memory caches.
            shadowGenerations.removeValue(forKey: modelID)
            shadowStates.removeValue(forKey: modelID)
            shadowEpochs.removeValue(forKey: modelID)
            shadowPayloadBytes.removeValue(forKey: modelID)
            pendingShadowPayloadBytes.removeValue(forKey: modelID)

            if deletedVectors > 0 {
                result[modelID] = deletedVectors
            }
        }
        return result
    }
}
