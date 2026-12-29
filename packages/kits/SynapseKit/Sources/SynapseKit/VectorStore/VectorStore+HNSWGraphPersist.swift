// VectorStore+HNSWGraphPersist.swift
// HNSW graph persistence to the hnsw_graph table.

import OSLog
import PersistenceKit

extension VectorStore {

    // MARK: - HNSW graph persistence (internal helpers and a test probe)

    /// Count persisted rows in the `hnsw_graph` table for one modelID partition.
    ///
    /// Internal — exposed for the HNSW persistence tests via `@testable import SynapseKit`,
    /// which assert the graph was written (row count > 0). Not for production use;
    /// production code reads graphs via `_loadHNSWGraphIfPresent`.
    internal func hnswGraphRowCount(for modelID: String) async throws -> Int {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        return try await storage.rowStore.count(
            table: "hnsw_graph",
            where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID))
        )
    }

    /// Persist the in-memory HNSW graph for one modelID partition to the
    /// `hnsw_graph` SQLite table.
    ///
    /// Replaces all existing rows for `modelID` with the current graph topology
    /// in a single transaction (delete-then-insert). Tombstoned nodes are
    /// excluded by `HNSWIndex.graphRows()` — the persisted graph is always
    /// live-node-only. If no graph is loaded for `modelID`, any stale rows are
    /// deleted.
    ///
    /// Called by: `rebuildHNSWIndex(for:)` (rebuild), `compactHNSWTombstones(for:)`
    /// (BETA), and `flush()` for partitions marked dirty by encode-path inserts
    /// or by a reconciled load (SPEC B-13h).
    func _persistHNSWGraph(for modelID: String) async throws {
        guard let hnsw = hnswIndices[modelID] else {
            // No in-memory graph — delete any stale persisted rows.
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID))
            )
            return
        }
        let hasGraph = await hnsw.hasGraph
        guard hasGraph else {
            _ = try await storage.rowStore.delete(
                table: "hnsw_graph",
                where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID))
            )
            return
        }
        let rows = await hnsw.graphRows()

        // Replace all rows for this modelID atomically: delete then insert.
        // A single transaction keeps the table consistent across the two
        // operations (no window where reads would see a partial graph).
        // One transaction block: another task's write waits for it to end
        // instead of joining it, and every write goes through the block's own
        // handle, so the block is atomic on every backend (PERSISTENCEKIT_SPEC B-2a).
        try await storage.transaction { txn in
            _ = try await txn.rowStore.delete(
                table: "hnsw_graph",
                where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(modelID))
            )
            for row in rows {
                let values: [String: TypedValue] = [
                    "model_id":   .text(modelID),
                    "node_idx":   .int(Int64(row.nodeIdx)),
                    "node_id":    .text(row.nodeID),
                    "layer":      .int(Int64(row.layer)),
                    "neighbours": .blob(row.neighboursBlob),
                    // v6: tag with the graph's generation so load can filter to
                    // the serving generation and reclaim can delete retired rows.
                    "generation": .int(row.generation)
                ]
                _ = try await txn.rowStore.insert(table: "hnsw_graph", values: values)
            }
        }
        log.info("VectorStore: HNSW graph persisted for modelID=\(modelID, privacy: .public), rows=\(rows.count)")
    }
}
