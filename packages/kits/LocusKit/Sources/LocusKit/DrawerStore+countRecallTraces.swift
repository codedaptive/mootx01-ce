// DrawerStore+countRecallTraces.swift
//
// `countRecallTraces`: Count all rows in the recall_trace table.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Count all rows in the recall_trace table.
    ///
    /// Used by estate-status reporting so trace-table growth is observable
    /// without requiring the caller to load every row. Returns the total
    /// row count across all targets and windows; includes both used and
    /// unused rows (the distinction is visible in the dreaming reward report,
    /// not here). An empty table returns 0.
    public func countRecallTraces() async throws -> Int {
        // Pass `where: nil` to query all rows — the RowStore protocol
        // defaults `where` to nil when no predicate is supplied, which
        // matches a SELECT * with no WHERE clause.
        let rows = try await storage.rowStore.query(
            table: "recall_trace",
            where: nil
        )
        return rows.count
    }
}
