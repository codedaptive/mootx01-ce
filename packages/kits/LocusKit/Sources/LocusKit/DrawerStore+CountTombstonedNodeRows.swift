// DrawerStore+CountTombstonedNodeRows.swift
//
// SQL `COUNT(*)` read of the tombstoned rows in the `nodes` table, for the composite topology-change signature.

import PersistenceKit

extension DrawerStore {

    /// Count the tombstoned rows in the `nodes` table using a SQL `COUNT(*)` query.
    ///
    /// Counts only rows with `lifecycle` 1 (tombstoned; 0 is active, and
    /// `NodeStore.tombstoneNode` sets 1). Bypasses row-decode entirely so no
    /// row data is loaded.
    ///
    /// For the composite topology-change signature
    /// (`GeniusLocusKit.topologyChangeSignature(for:)`), so the autonomic
    /// governor can see node tombstones, which leave the total row count unchanged.
    ///
    /// - Complexity: single `SELECT COUNT(*) FROM nodes WHERE lifecycle = 1`.
    public func countTombstonedNodeRows() async throws -> Int {
        try await storage.rowStore.count(
            table: NodeStore.table, where: .eq(NodeStore.col("lifecycle"), .int(1)))
    }
}
