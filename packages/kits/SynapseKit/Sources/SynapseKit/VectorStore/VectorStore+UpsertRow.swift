// VectorStore+UpsertRow.swift
// Single-row upserts, write generations and serving-row reads.

import Foundation
import PersistenceKit

extension VectorStore {

    /// Upsert one `vectors` table row under the model's current write
    /// generation (shadow while a rebuild is 'building', serving otherwise).
    ///
    /// - Parameter rowStore: where the row is written. Pass a transaction
    ///   block's `txn.rowStore` when the row is part of a caller's block, so
    ///   it is in that transaction on every backend (PERSISTENCEKIT_SPEC
    ///   B-2a). nil = this store's own row store.
    /// - Returns: true when the row was written under a shadow generation,
    ///   in which case the caller must leave the resident structures alone.
    func _upsertVectorRow(
        itemID: String,
        vectorIndex: UInt32,
        payload: VectorPayload,
        modelID: String,
        modelVersion: String,
        filedAt: Date,
        into rowStore: (any RowStore)? = nil
    ) async throws -> Bool {
        let (writeGen, isShadowWrite) = try await _writeGeneration(for: modelID, into: rowStore)

        // Accumulate peak shadow payload bytes (measured, not estimated).
        if isShadowWrite {
            _noteOrdinaryShadowEpoch(for: modelID, generation: writeGen)
            shadowPayloadBytes[modelID, default: 0] += Int64(payload.bytes.count)
        }

        let values: [String: TypedValue] = [
            "id":           .uuid(UUID()),
            "item_id":      .text(itemID),
            "vector_index": .int(Int64(vectorIndex)),
            "model_id":     .text(modelID),
            "model_version":.text(modelVersion),
            "kind":         .int(Int64(payload.kind.rawValue)),
            "dim":          .int(Int64(payload.dim)),
            "payload":      .blob(Data(payload.bytes)),
            // Scale: .null for nil; PersistenceKit has no Optional TypedValue case.
            "scale":        payload.scale.map { TypedValue.float(Double($0)) } ?? TypedValue.null,
            "filed_at":     .timestamp(filedAt),
            // Shadow-swap generation tag.
            "generation":   .int(writeGen)
        ]
        let written = try await (rowStore ?? storage.rowStore).upsert(
            table: "vectors",
            values: values,
            conflictColumns: ["item_id", "vector_index", "model_id", "generation"]
        )
        residentRevision.bump()
        if rowStore == nil, commitObservation != nil {
            locallyMirroredChanges[MirroredVectorChange(key: written.key, values: values), default: 0] += 1
        }
        return isShadowWrite
    }

    /// Caller transactions select through their own row store, including on
    /// backends where the ordinary store uses a different connection.
    func _writeGeneration(
        for modelID: String, into rows: (any RowStore)?
    ) async throws -> (generation: Int64, shadow: Bool) {
        guard let rows else {
            if let shadow = try await _shadowGeneration(for: modelID) { return (shadow, true) }
            return (try await _servingGeneration(for: modelID), false)
        }
        let registry = try await rows.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text(modelID)),
            orderBy: [], limit: 1, offset: nil)
        if let row = registry.first, case .text("building")? = row["shadow_state"],
           case let .int(shadow)? = row["shadow_generation"] {
            return (shadow, true)
        }
        if let row = registry.first, case let .int(serving)? = row["serving_generation"] {
            return (serving, false)
        }
        return (0, false)
    }

    /// The serving-generation row at `(itemID, vectorIndex, modelID)` as the
    /// table holds it now: its payload, model version and the generation
    /// selected in the same transaction, or nil when there is no such row or
    /// it does not decode (neither lane serves an
    /// undecodable row). Read by the single-row mirror under the write-mirror
    /// turn, so the mirror applies the row the table holds rather than the
    /// payload its own write carried (SPEC B-13h mirror order).
    func _servingRow(
        itemID: String,
        vectorIndex: UInt32,
        modelID: String
    ) async throws -> (payload: VectorPayload, modelVersion: String, generation: Int64)? {
        let selection = try await storage.transaction(isolation: .serializable) { txn in
            let servingGen = try await Self._registryServingGeneration(for: modelID, in: txn.rowStore)
            return (rows: try await txn.rowStore.query(
                table: "vectors", where: .and([
                    .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
                    .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(vectorIndex))),
                    .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "vectors", name: "generation"), .int(servingGen))
                ]), orderBy: [], limit: 1, offset: nil), generation: servingGen)
        }
        guard let row = selection.rows.first,
              let payload = Self.decodePayload(from: row),
              case let .text(modelVersion) = row["model_version"] ?? .null
        else { return nil }
        return (payload: payload, modelVersion: modelVersion, generation: selection.generation)
    }
}
