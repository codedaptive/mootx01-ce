// InMemoryStateActor+Introspection.swift
//
// Introspection snapshot of the in-memory state.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    /// Capture an introspection snapshot from the current state.
    ///
    /// InMemory fields:
    /// - logicalSizeBytes: approximate in-memory footprint, estimated as the
    ///   sum of row count * 256 bytes (a conservative average per row for
    ///   dict-of-TypedValue storage overhead) plus blob bytes.
    ///   This is a rough signal, not a precise allocator measurement.
    /// - rowCount: sum of all row counts across all tables.
    /// - blobCount: number of blob entries.
    /// - transactionRollbackCount: incremented each time a transaction level
    ///   (`transaction` or dataset `appendRows`, nested levels included) rolls
    ///   back. The actor tracks this as a monotone counter.
    func introspectionSnapshot() -> (rowCount: Int, blobCount: Int, rollbackCount: Int64, approxBytes: Int64) {
        let rows = state.tables.values.map { $0.rows.count }.reduce(0, +)
        let blobs = state.blobs.count
        // Approximate size: row overhead (256 B avg) + actual blob bytes.
        let blobBytes = state.blobs.values.map { Int64($0.count) }.reduce(0, +)
        let approxBytes = Int64(rows) * 256 + blobBytes
        return (rows, blobs, rollbackStats, approxBytes)
    }
}
