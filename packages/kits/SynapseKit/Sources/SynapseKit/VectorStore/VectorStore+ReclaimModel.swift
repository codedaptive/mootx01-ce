// VectorStore+ReclaimModel.swift
// Reclaiming one model's superseded rows.

import PersistenceKit

extension VectorStore {

    /// Reclaim one model's superseded rows through `rows`, a transaction
    /// block's handle, so the keep-set and the deletes see one registry state.
    ///
    /// Reads the model's `vector_generations` row, keeps its serving generation
    /// and its 'building' shadow generation (if any), and deletes every other
    /// generation's `vectors` rows (at most `batchLimit` of them when bounded).
    /// An unbounded pass also deletes the other generations' `hnsw_graph` rows
    /// and clears a 'pending-reclaim' state; a bounded pass leaves both for the
    /// next pass. The delete is idempotent: re-running finds nothing to delete.
    static func _reclaimModel(_ modelID: String, batchLimit: Int?,
                              in rows: any RowStore, revision: VectorResidentRevision) async throws -> ReclaimOutcome {
        let regRows = try await rows.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = regRows.first,
              case let .int(servingGen) = row["serving_generation"] ?? .null else {
            return ReclaimOutcome(deletedVectors: 0, clearedPendingReclaim: false)
        }

        // A 'building' shadow is active whichever process began it, so its
        // generation is kept. A 'pending-reclaim' row has a NULL
        // shadow_generation, so only the serving generation is kept for it.
        let activeShadow: Int64?
        if case let .int(sg) = row["shadow_generation"] ?? .null,
           case let .text(state) = row["shadow_state"] ?? .null,
           state == "building" {
            activeShadow = sg
        } else {
            activeShadow = nil
        }

        // Superseded vectors rows: model_id = X AND generation ≠ servingGen
        // AND (if a shadow is building) generation ≠ activeShadow.
        var predParts: [StoragePredicate] = [
            .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
            .not(.eq(Column(table: "vectors", name: "generation"), .int(servingGen)))
        ]
        if let active = activeShadow {
            predParts.append(.not(.eq(Column(table: "vectors", name: "generation"), .int(active))))
        }
        let pred: StoragePredicate = .and(predParts)

        if let cap = batchLimit {
            // Bounded pass: SELECT ids LIMIT cap, then DELETE WHERE id IN (those
            // ids). Never DELETE…LIMIT: SQLITE_ENABLE_UPDATE_DELETE_LIMIT is
            // absent in many SQLite builds (including the PersistenceKit-bundled
            // one). Registry state is left intact so the next pass can resume;
            // hnsw_graph cleanup and the registry clear happen only on the
            // unbounded pass.
            let idRows = try await rows.query(
                table: "vectors",
                where: pred,
                orderBy: [],
                limit: cap,
                offset: nil,
                columns: ["id"]
            )
            guard !idRows.isEmpty else {
                return ReclaimOutcome(deletedVectors: 0, clearedPendingReclaim: false)
            }
            // Delete exactly the fetched rows. `cap` is the caller's, so the
            // id list is deleted InList.chunkSize ids per statement.
            let deleted = try await rows.deleteIn(
                table: "vectors",
                column: Column(table: "vectors", name: "id"),
                values: idRows.compactMap { $0["id"] },
                extra: .eq(Column(table: "vectors", name: "model_id"), .text(modelID))
            )
            revision.bump()
            return ReclaimOutcome(deletedVectors: deleted, clearedPendingReclaim: false)
        }

        let deleted = try await rows.delete(table: "vectors", where: pred)
        revision.bump()

        // hnsw_graph rows at any generation other than serving and the
        // building shadow: the same keep-set as the vectors predicate above.
        var graphParts: [StoragePredicate] = [
            .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID)),
            .not(.eq(Column(table: "hnsw_graph", name: "generation"), .int(servingGen)))
        ]
        if let active = activeShadow {
            graphParts.append(.not(.eq(Column(table: "hnsw_graph", name: "generation"), .int(active))))
        }
        _ = try await rows.delete(table: "hnsw_graph", where: .and(graphParts))

        // Clear 'pending-reclaim' state from the registry row read above.
        guard case let .text(state) = row["shadow_state"] ?? .null, state == "pending-reclaim" else {
            revision.bump()
            return ReclaimOutcome(deletedVectors: deleted, clearedPendingReclaim: false)
        }
        _ = try await rows.upsert(
            table: "vector_generations",
            values: [
                "model_id":          .text(modelID),
                "serving_generation":.int(servingGen),
                "shadow_generation": .null,
                "shadow_state":      .null
            ],
            conflictColumns: ["model_id"]
        )
        revision.bump()
        return ReclaimOutcome(deletedVectors: deleted, clearedPendingReclaim: true)
    }
}
