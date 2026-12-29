// DrawerStore+CountNodeRows.swift
//
// SQL `COUNT(*)` read of every row in the `nodes` table, for the composite topology-change signature.

import PersistenceKit

extension DrawerStore {

    /// Count all rows in the `nodes` table using a SQL `COUNT(*)` query.
    ///
    /// Returns the total row count including tombstoned nodes. Unlike
    /// decoding the nodes, this bypasses row-decode entirely so no row data
    /// is loaded.
    ///
    /// For the composite topology-change signature
    /// (`GeniusLocusKit.topologyChangeSignature(for:)`), so the autonomic
    /// governor can see node adds between cadences.
    ///
    /// - Complexity: single `SELECT COUNT(*) FROM nodes`.
    public func countNodeRows() async throws -> Int {
        try await storage.rowStore.count(table: NodeStore.table, where: nil)
    }
}
