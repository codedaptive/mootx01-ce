// VectorStore+FindByKeyword.swift
// Keyword search over item ids.

import Foundation
import IntellectusLib
import PersistenceKit

extension VectorStore {

    /// Keyword pre-filter: returns item IDs whose item_id
    /// contains the query as a substring. The query matches literally:
    /// `%`, `_` and `\` in it are ordinary characters, not LIKE wildcards
    /// or escapes (ASCII letters still compare case-insensitively, per
    /// PersistenceKit's LIKE rule). Full BM25 keyword scoring
    /// is CorpusKit's responsibility; this surface is for hybrid-
    /// retrieval callers that need a quick keyword pass.
    ///
    /// Telemetry: emits `synapsekit.search.keyword_result_count` when enabled.
    public func findByKeyword(_ query: String, limit: Int) async throws -> [String] {
        // Empty query would become LIKE '%%', scanning every row — fail-safe: return
        // empty immediately. No caller depends on empty-query-returns-all (confirmed).
        guard !query.isEmpty else { return [] }
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        // `limit` counts DISTINCT item IDs, not rows: the vectors table holds
        // many rows per item (one per model slot, plus span rows), so a row
        // limit would shrink the probe window. Page the row query until
        // `limit` distinct IDs are collected or the table is exhausted.
        var seen = Set<String>()
        var out: [String] = []
        let pageSize = 8192
        var offset = 0
        // Build the generation predicate ONCE outside the page loop —
        // _servingGenPredicate hits the registry table and updates the in-memory cache;
        // repeating it per page would be wasteful AND would give inconsistent results
        // if a swap commits mid-iteration. The predicate is stable for this call's lifetime.
        let genFilter = try await _servingGenPredicate()
        while out.count < limit {
            // Project only `item_id` — payload blobs are irrelevant here and
            // can be enormous on rich estates. A LIKE scan over item_id is
            // already fast (item_id is short text); reading the full row would
            // transfer the payload blob from disk on every scanned row.
            // The `columns: ["item_id"]` projection is honoured per backend.
            // SQLite and PostgreSQL emit a narrow SELECT item_id ..., so the
            // payload is not selected, decoded or returned. InMemory holds
            // full rows in memory: it evaluates the predicate and ordering on
            // the full row, then returns only item_id, so no transfer is saved
            // there.
            // CachingRowStore and HashingRowStore forward the projection to
            // their backing store. A conformer outside PersistenceKit that does
            // not override the projection does a full read.
            // Note: `generation` and `model_id` are referenced in genFilter but
            // NOT in the columns projection. SQL backends evaluate WHERE before
            // SELECT, and InMemory evaluates the predicate against the full row
            // before narrowing, so the predicate columns need not be listed.
            let rows = try await storage.rowStore.query(
                table: "vectors",
                where: .and([
                    // The query is escaped with `\` so its `%`, `_` and `\`
                    // match themselves; only the surrounding `%` are wildcards.
                    .like(Column(table: "vectors", name: "item_id"),
                          "%" + StoragePredicate.escapeLikeLiteral(query, escape: "\\") + "%",
                          escape: "\\"),
                    genFilter  // Restrict to serving-generation rows only
                ]),
                orderBy: [
                    OrderClause(
                        column: Column(table: "vectors", name: "item_id"),
                        direction: .ascending
                    )
                ],
                limit: pageSize,
                offset: offset,
                columns: ["item_id"]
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

        let count = out.count
        Intellectus.report(.metric(
            name: "synapsekit.search.keyword_result_count",
            value: Double(count),
            tags: ["kit": "SynapseKit"],
            ts: Date().timeIntervalSince1970
        ))

        return out
    }
}
