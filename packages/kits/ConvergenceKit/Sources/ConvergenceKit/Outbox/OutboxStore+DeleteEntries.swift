// OutboxStore+DeleteEntries.swift
//
// The by-row-key drop of outbox entries inside the caller's transaction.

import Foundation
import PersistenceKit
import SubstrateTypes

extension OutboxStore {

    // MARK: - Drop by row key

    /// Drop every outbox entry, active or parked, whose `table_name` is
    /// `tableName` and whose `row_key` is one of `rowKeys`, inside the
    /// caller's transaction.
    ///
    /// It lets a consumer that erases rows keep their queued outbound payloads
    /// from leaving the device. CorpusKit's expunge is the intended
    /// caller; no consumer calls it yet. Parked entries are dropped too,
    /// because an erased payload must never be sent.
    /// Each append coalesces to at most one entry per `(table, row key)` per
    /// stored spelling of the key, so this removes that queued payload. A
    /// storage written by both ports can hold one entry per spelling (Swift
    /// writes `uuidString`, uppercase; Rust writes it lowercase), and this
    /// removes both.
    ///
    /// It runs in `transaction`, so a rollback keeps the entries. It uses
    /// `deleteSync`, so the purge never produces an outbox entry of its own
    /// (I-10). Keys are deduplicated; an empty `rowKeys` returns 0 without
    /// touching storage. Keys are bound at most `InList.chunkSize` per
    /// statement.
    ///
    /// The store does not ensure its table. The caller must have run
    /// `CKSideSchema.ensure(storage:)` on the same storage instance; otherwise
    /// the storage's own error for the missing table propagates. Every
    /// storage error propagates unchanged.
    ///
    /// - Parameters:
    ///   - tableName: Application table of the erased rows.
    ///   - rowKeys: Primary keys of the erased rows.
    ///   - transaction: The caller's open transaction.
    /// - Returns: Number of entries removed.
    @discardableResult
    public static func deleteEntries(
        tableName: String,
        rowKeys: [UUID],
        in transaction: any StorageTransaction
    ) async throws -> Int {
        try await SideTableRowKeyDrop.delete(
            sideTable: table, tableName: tableName, rowKeys: rowKeys, in: transaction)
    }
}
