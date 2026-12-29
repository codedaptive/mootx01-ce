// VectorStore+Vectors.swift
// Reads of every stored vector for a set of items.

import PersistenceKit

extension VectorStore {

    /// The payloads stored under `(itemID, vectorIndex, modelID)` for every
    /// id in `itemIDs`, serving generation only, keyed by item id.
    ///
    /// The batched twin of `getPayload(itemID:vectorIndex:modelID:)`: one
    /// statement per `payloadQueryIDChunk` ids instead of one per id. Ids
    /// with no row, and rows whose payload fails to decode, are absent from
    /// the map, exactly as `getPayload` returns nil for them. The result is
    /// independent of the order and multiplicity of `itemIDs`. The table's
    /// `UNIQUE(item_id, vector_index, model_id, generation)` holds one row per
    /// key at the serving generation, so no id can map to two rows.
    ///
    /// - Parameters:
    ///   - itemIDs: the item ids to read; duplicates are read once.
    ///   - modelID: the model the rows were written under.
    ///   - vectorIndex: 0 for the binary engram, 1 for the float payload.
    /// - Returns: `itemID → payload` for every id with a decodable row.
    /// - Throws: a storage error from the row read; a negative
    ///   `vectorIndex` is rejected as an invalid payload request.
    public func vectors(
        forItemIDs itemIDs: [String],
        modelID: String,
        vectorIndex: Int
    ) async throws -> [String: VectorPayload] {
        guard vectorIndex >= 0 else {
            throw SynapseKitError.invalidPayload("vectorIndex must be non-negative, got \(vectorIndex)")
        }
        guard !itemIDs.isEmpty else { return [:] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let servingGen = try await _servingGeneration(for: modelID)
        // Sorted so the statements a given id set issues are the same on
        // every call; the map the caller receives is order-free either way.
        let unique = Array(Set(itemIDs)).sorted()
        var result: [String: VectorPayload] = [:]
        result.reserveCapacity(unique.count)
        var start = 0
        while start < unique.count {
            let end = min(start + Self.payloadQueryIDChunk, unique.count)
            let chunk = unique[start..<end].map { TypedValue.text($0) }
            start = end
            let rows = try await storage.rowStore.query(
                table: "vectors",
                where: .and([
                    .in(Column(table: "vectors", name: "item_id"), chunk),
                    .eq(Column(table: "vectors", name: "vector_index"), .int(Int64(vectorIndex))),
                    .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "vectors", name: "generation"), .int(servingGen)),
                ]),
                orderBy: [],
                limit: nil,
                offset: nil
            )
            for row in rows {
                guard case let .text(itemID) = row["item_id"] ?? .null,
                      let payload = Self.decodePayload(from: row) else { continue }
                result[itemID] = payload
            }
        }
        return result
    }

    /// Return itemID's rows at each model's serving generation, ordered by filed_at ASC.
    public func vectors(forItemID itemID: String) async throws -> [StoredVector] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // Use the table-wide serving-gen predicate so shadow rows are excluded.
        // vectors(forItemID:) scans all models for this item, so we use _servingGenPredicate
        // which handles every model's serving generation.
        let genFilter = try await _servingGenPredicate()
        let rows = try await storage.rowStore.query(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(itemID)),
                genFilter
            ]),
            orderBy: [
                OrderClause(
                    column: Column(table: "vectors", name: "filed_at"),
                    direction: .ascending
                )
            ],
            limit: nil,
            offset: nil
        )
        var out: [StoredVector] = []
        for row in rows {
            guard let stored = Self.storedVector(from: row) else { continue }
            out.append(stored)
        }
        return out
    }
}
