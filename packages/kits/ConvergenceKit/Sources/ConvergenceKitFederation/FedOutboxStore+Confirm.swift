// FedOutboxStore+Confirm.swift
//
// FedOutboxStore's removal side: confirm (delete on transport success) and
// deleteEntries (drop by row key).

import ConvergenceKit
import Foundation
import PersistenceKit

extension FedOutboxStore {

    // MARK: - Confirm (delete on transport success)

    /// Delete the outbox entries identified by `ids`, signalling that the
    /// relay transport has successfully delivered those records.
    ///
    /// Only the entries listed in `ids` are removed; any entries appended
    /// after the batch was read remain in the outbox for the next cycle.
    public static func confirm(
        ids: [UUID],
        from storage: any Storage,
        table: String
    ) async throws {
        guard !ids.isEmpty else { return }
        for id in ids {
            _ = try await storage.rowStore.delete(
                table: table,
                where: .eq(Column(table: table, name: "id"), .uuid(id))
            )
        }
    }

    // MARK: - Drop by row key

    /// Drop every outbox entry of `table` whose `table_name` is `tableName`
    /// and whose `row_key` is one of `rowKeys`, inside the caller's
    /// transaction.
    ///
    /// This is how a consumer that erases rows (CorpusKit's expunge)
    /// keeps their queued outbound payloads from reaching any peer. Each
    /// append coalesces to at most one entry per `(table, row key)` per stored
    /// spelling of the key, so this removes that queued payload. A storage
    /// written by both ports can hold one entry per spelling (Swift writes
    /// `uuidString`, uppercase; Rust writes it lowercase), and this removes
    /// both.
    ///
    /// It runs in `transaction`, so a rollback keeps the entries. It uses
    /// `deleteSync`, so the purge is echo-safe (I-10). Keys are deduplicated;
    /// an empty `rowKeys` returns 0 without touching storage. Keys are bound at
    /// most `InList.chunkSize` per statement.
    ///
    /// The store does not ensure its table. The caller must have run the
    /// Federation engine's `enable` on the same storage instance; otherwise
    /// the storage's own error for the missing table propagates. Every
    /// storage error propagates unchanged.
    ///
    /// - Parameters:
    ///   - tableName: Application table of the erased rows.
    ///   - rowKeys: Primary keys of the erased rows.
    ///   - transaction: The caller's open transaction.
    ///   - table: The outbox side table, `FederationSyncEngine.outboxTable`.
    /// - Returns: Number of entries removed.
    @discardableResult
    public static func deleteEntries(
        tableName: String,
        rowKeys: [UUID],
        in transaction: any StorageTransaction,
        table: String
    ) async throws -> Int {
        try await SideTableRowKeyDrop.delete(
            sideTable: table, tableName: tableName, rowKeys: rowKeys, in: transaction)
    }
}
