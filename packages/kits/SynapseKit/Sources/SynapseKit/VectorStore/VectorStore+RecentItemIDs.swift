// VectorStore+RecentItemIDs.swift
// Most recently filed item ids.

import PersistenceKit

extension VectorStore {

    /// The most recently filed DISTINCT item IDs, newest first.
    ///
    /// The probe-enumeration surface for sweep consumers (the contradiction
    /// hunter, VectorSimilaritySignal): a bounded sweep should examine the
    /// NEWEST content first — new memories are the ones that need
    /// contradiction/association screening against the existing estate, and
    /// a recency window composes with the hunter's `filedAfter` watermark.
    /// `findByKeyword` orders by ascending item_id, which is unrelated to
    /// capture time: a bounded window over it is static, and newly captured
    /// items' content-addressed UUIDs rarely sort into it.
    ///
    /// `limit` counts DISTINCT item IDs (rows are many-per-item); pages the
    /// row query until `limit` IDs are collected or the table is exhausted.
    /// Ties on filed_at break by item_id ascending for determinism.
    public func recentItemIDs(limit: Int) async throws -> [String] {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        var seen = Set<String>()
        var out: [String] = []
        let pageSize = 8192
        var offset = 0
        // Build generation predicate once before the page loop.
        // Without this filter, shadow rows from all models pollute the recency
        // window — e.g. a shadow-only item (written under beginShadowGeneration
        // but not yet published) would appear as if it were live content.
        let genFilter = try await _servingGenPredicate()
        while out.count < limit {
            // Project only `item_id` and `filed_at` — those are the only
            // columns this function needs. Combined with the composite index
            // `idx_vectors_filed_at_item` (v4, columns: [filed_at, item_id]),
            // SQLite would satisfy this as a covering index scan when `where: nil`,
            // but the generation predicate references `generation` and
            // `model_id`, which are NOT in that index. SQLite must therefore
            // consult the main table for each candidate row.
            // TRADE-OFF: correctness (only serving rows) takes priority over the
            // covering-index optimisation here. The query remains bounded (pageSize
            // limit) and the payload blob is still excluded by the column projection.
            let rows = try await storage.rowStore.query(
                table: "vectors",
                where: genFilter,  // Restrict to serving-generation rows only
                orderBy: [
                    OrderClause(
                        column: Column(table: "vectors", name: "filed_at"),
                        direction: .descending
                    ),
                    OrderClause(
                        column: Column(table: "vectors", name: "item_id"),
                        direction: .ascending
                    ),
                ],
                limit: pageSize,
                offset: offset,
                columns: ["item_id", "filed_at"]
            )
            for row in rows {
                if case let .text(itemID) = row["item_id"] ?? .null {
                    if seen.insert(itemID).inserted, out.count < limit {
                        out.append(itemID)
                    }
                }
            }
            if rows.count < pageSize { break }  // table exhausted
            offset += pageSize
        }
        return out
    }
}
