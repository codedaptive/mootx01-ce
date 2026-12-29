// VectorStore+SpanVectorReads.swift
// Tolerant and strict reads of encoder span rows.

import PersistenceKit

extension VectorStore {

    // MARK: - Read

    /// The span rows of every item in `itemIDs` under `modelID`, serving
    /// generation only, keyed by item id and ordered by span index.
    ///
    /// Items with no span rows are absent from the result (the rerank stage
    /// keeps them at their lexical rank). Ids are queried in chunks of
    /// `spanQueryIDChunk`, so a 1000-item head is two statements. A row whose
    /// payload, scale, or `ext` is malformed is skipped, matching the store's
    /// other read paths (`storedVector(from:)`), because one bad row must not
    /// take a query down.
    public func spanVectors(
        itemIDs: [String],
        modelID: String
    ) async throws -> [String: [SpanVectorRow]] {
        guard !itemIDs.isEmpty else { return [:] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let servingGen = try await _servingGeneration(for: modelID)
        var result: [String: [SpanVectorRow]] = [:]
        let unique = Array(Set(itemIDs))
        var start = 0
        while start < unique.count {
            let end = min(start + Self.spanQueryIDChunk, unique.count)
            let chunk = unique[start..<end].map { TypedValue.text($0) }
            start = end
            let rows = try await storage.rowStore.query(
                table: "vectors",
                where: .and([
                    .in(Column(table: "vectors", name: "item_id"), chunk),
                    .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.int8.rawValue))),
                    .eq(Column(table: "vectors", name: "generation"), .int(servingGen)),
                ]),
                orderBy: [
                    OrderClause(column: Column(table: "vectors", name: "item_id"), direction: .ascending),
                    OrderClause(column: Column(table: "vectors", name: "vector_index"), direction: .ascending),
                ],
                limit: nil,
                offset: nil
            )
            for row in rows {
                guard case let .text(itemID) = row["item_id"] ?? .null,
                      let span = Self.spanRow(from: row) else { continue }
                result[itemID, default: []].append(span)
            }
        }
        return result
    }

    /// Read every requested serving-generation span row without discarding
    /// malformed rows, returning a receipt that can be revalidated before a
    /// strict transcript result is applied.
    ///
    /// This API is intentionally separate from `spanVectors`: generic recall
    /// keeps its established tolerant behavior. A strict caller must reject a
    /// nonempty `malformedRows` collection and call
    /// `revalidatesStrictSpanVectorSnapshot` before publishing its result.
    public func strictSpanVectorSnapshot(
        itemIDs: [String],
        modelID: String
    ) async throws -> StrictSpanVectorSnapshot {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let servingGeneration = try await _servingGeneration(for: modelID)
        guard !itemIDs.isEmpty else {
            return StrictSpanVectorSnapshot(
                modelID: modelID, servingGeneration: servingGeneration,
                rows: [:], malformedRows: [])
        }
        var result: [String: [SpanVectorRow]] = [:]
        var malformed: [StrictSpanVectorMalformedRow] = []
        let unique = Array(Set(itemIDs))
        var start = 0
        while start < unique.count {
            let end = min(start + Self.spanQueryIDChunk, unique.count)
            let chunk = unique[start..<end].map { TypedValue.text($0) }
            start = end
            let rows = try await storage.rowStore.query(
                table: "vectors",
                where: .and([
                    .in(Column(table: "vectors", name: "item_id"), chunk),
                    .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.int8.rawValue))),
                    .eq(Column(table: "vectors", name: "generation"), .int(servingGeneration)),
                ]),
                orderBy: [
                    OrderClause(column: Column(table: "vectors", name: "item_id"), direction: .ascending),
                    OrderClause(column: Column(table: "vectors", name: "vector_index"), direction: .ascending),
                ],
                limit: nil,
                offset: nil
            )
            for row in rows {
                // The query predicate admits only requested, text item ids
                // written by VectorStore. Keep a malformed row observable if
                // a damaged database violates that shape nonetheless.
                guard case let .text(itemID) = row["item_id"] ?? .null else {
                    continue
                }
                if let span = Self.spanRow(from: row) {
                    result[itemID, default: []].append(span)
                } else {
                    malformed.append(StrictSpanVectorMalformedRow(
                        itemID: itemID, index: Self.spanIndex(from: row)))
                }
            }
        }
        return StrictSpanVectorSnapshot(
            modelID: modelID, servingGeneration: servingGeneration,
            rows: result, malformedRows: malformed)
    }

    /// Whether `snapshot` still describes the serving generation of its
    /// model. It makes no content claim; strict callers validate every row's
    /// content version separately.
    public func revalidatesStrictSpanVectorSnapshot(
        _ snapshot: StrictSpanVectorSnapshot
    ) async throws -> Bool {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        return try await _servingGeneration(for: snapshot.modelID) == snapshot.servingGeneration
    }
}
