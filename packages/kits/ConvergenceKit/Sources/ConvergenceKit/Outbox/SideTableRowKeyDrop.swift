// SideTableRowKeyDrop.swift
//
// The by-row-key drop shared by the outbox stores and the pending-skew queue.

import Foundation
import PersistenceKit

// MARK: - SideTableRowKeyDrop

/// The by-row-key drop shared by `OutboxStore.deleteEntries`,
/// `FedOutboxStore.deleteEntries` and `PendingSkewQueue.deleteEntries`.
///
/// The three store calls reach four side tables: `_ck_outbox`, `_fed_outbox`,
/// and the pending-skew queues `_ck_pending_skew` and `_fed_pending_skew`
/// (`PendingSkewQueue.deleteEntries` takes the table name). All four carry
/// `table_name` and `row_key` TEXT columns. The key is bound in both
/// spellings a port writes: Swift stores `UUID.uuidString` (uppercase), Rust
/// stores the lowercase form. Matching
/// both means a storage written by either port, or by both, is cleared.
package enum SideTableRowKeyDrop {

    /// Delete every row of `sideTable` whose `table_name` is `tableName` and
    /// whose `row_key` is either spelling of one of `rowKeys`, through
    /// `transaction.rowStore.deleteSync` (echo-safe, I-10), at most
    /// `InList.chunkSize` bound keys per statement.
    ///
    /// An empty `rowKeys` returns 0 without touching storage. No declaration
    /// check is made here; a missing table surfaces as the storage's own
    /// error. Every error propagates unchanged.
    ///
    /// - Returns: The total number of rows deleted across the chunks.
    package static func delete(
        sideTable: String,
        tableName: String,
        rowKeys: [UUID],
        in transaction: any StorageTransaction
    ) async throws -> Int {
        var seen = Set<String>()
        var values: [TypedValue] = []
        for key in rowKeys {
            let upper = key.uuidString
            for spelling in [upper, upper.lowercased()] where seen.insert(spelling).inserted {
                values.append(.text(spelling))
            }
        }
        guard !values.isEmpty else { return 0 }
        let rowKeyColumn = Column(table: sideTable, name: "row_key")
        let tableNameMatch = StoragePredicate.eq(
            Column(table: sideTable, name: "table_name"), .text(tableName))
        var deleted = 0
        for chunk in InList.chunks(values) {
            deleted += try await transaction.rowStore.deleteSync(
                table: sideTable,
                where: InList.predicate(column: rowKeyColumn, chunk: chunk, extra: tableNameMatch))
        }
        return deleted
    }
}
