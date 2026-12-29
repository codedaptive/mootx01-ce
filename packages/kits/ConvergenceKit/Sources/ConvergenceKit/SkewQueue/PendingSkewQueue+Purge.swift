// PendingSkewQueue+Purge.swift
//
// Removal of held entries for rows the consumer erased (drop by row key)
// and for rows a winning tombstone deleted (tombstone purge).

import Foundation
import PersistenceKit
import SubstrateTypes

extension PendingSkewQueue {

    // MARK: - Drop by row key

    /// Drop every held entry of `sideTable` whose `table_name` is `tableName`
    /// and whose `row_key` is one of `rowKeys`, inside the caller's
    /// transaction.
    ///
    /// This is how a receiver discards held records of rows its consumer has
    /// erased, so a later replay cannot bring them back. The queue
    /// holds one entry per `(table, row key, HLC)`, so several entries may be
    /// dropped for one key. Both stored spellings of a key are matched (Swift
    /// writes `uuidString`, uppercase; Rust writes it lowercase), so a storage
    /// written by both ports is cleared.
    ///
    /// It runs in `transaction`, so a rollback keeps the entries. It uses
    /// `deleteSync`, so the purge is echo-safe (I-10). Keys are deduplicated;
    /// an empty `rowKeys` returns 0 without touching storage. Keys are bound at
    /// most `InList.chunkSize` per statement.
    ///
    /// The queue does not ensure its table. The caller must have run the
    /// owning ensure on the same storage instance: `CKSideSchema.ensure(storage:)`
    /// for `_ck_pending_skew`, the Federation engine's `enable` for
    /// `_fed_pending_skew`. Otherwise the storage's own error for the missing
    /// table propagates. Every storage error propagates unchanged.
    ///
    /// - Parameters:
    ///   - tableName: Application table of the erased rows.
    ///   - rowKeys: Primary keys of the erased rows.
    ///   - transaction: The caller's open transaction.
    ///   - sideTable: `CKSideSchema.pendingSkewTable` for CloudKit;
    ///                `FederationSyncEngine.pendingSkewTable` for Federation.
    /// - Returns: Number of held entries removed.
    @discardableResult
    public static func deleteEntries(
        tableName: String,
        rowKeys: [UUID],
        in transaction: any StorageTransaction,
        sideTable: String
    ) async throws -> Int {
        try await SideTableRowKeyDrop.delete(
            sideTable: sideTable, tableName: tableName, rowKeys: rowKeys, in: transaction)
    }

    // MARK: - Tombstone purge

    /// Purge skew-queue entries for a (table, rowKey) whose stored record HLC
    /// is strictly OLDER than the winning tombstone HLC.
    ///
    /// WHY only older entries are removed:
    /// A future-schema entry whose HLC is NEWER than the tombstone represents a
    /// write that postdates the delete event. On replay (after a schema update),
    /// that newer record would win the LWW gate and override the delete, which is
    /// correct — it is a legitimate re-create. Removing it here would silence a
    /// valid write. Only entries that the tombstone's own LWW gate would have
    /// defeated are safe to discard.
    ///
    /// - Parameters:
    ///   - tableName: Application table of the deleted row.
    ///   - rowKey: UUID of the deleted row.
    ///   - tombstoneHLC: The HLC of the winning tombstone. Entries with a stored
    ///                   record HLC strictly less than this value are deleted.
    ///   - storage: The local PersistenceKit storage.
    ///   - sideTable: Pending-skew table name (`_ck_pending_skew` or `_fed_pending_skew`).
    @discardableResult
    public static func deleteMatchingOlderThan(
        tableName: String,
        rowKey: UUID,
        tombstoneHLC: PackedHLC,
        from storage: any Storage,
        sideTable: String
    ) async throws -> Int {
        // Query all entries for this (table_name, row_key). The per-row count is
        // typically 0–2 (a row rarely accumulates multiple held schema versions),
        // so loading them all to decode the payload HLC is inexpensive.
        let candidates = try await storage.rowStore.query(
            table: sideTable,
            where: .and([
                .eq(Column(table: sideTable, name: "table_name"), .text(tableName)),
                .eq(Column(table: sideTable, name: "row_key"),    .text(rowKey.uuidString)),
            ])
        )
        guard !candidates.isEmpty else { return 0 }

        // Decode each payload to read its HLC; delete entries older than the tombstone.
        var purgedCount = 0
        for row in candidates {
            guard case .blob(let payloadData) = row["payload"],
                  let record = try? SyncWireJSON.decode(SyncRecord.self, from: payloadData)
            else { continue }

            // Compare with HLC's Comparable conformance from SubstrateTypes.
            // The packed uint64 form is not used here.
            if record.hlc.asHLC < tombstoneHLC.asHLC {
                // This entry predates the tombstone. Deleting it prevents indefinite
                // retention of a payload that the tombstone has already superseded.
                if case .uuid(let entryID) = row["id"] {
                    _ = try? await storage.rowStore.deleteSync(
                        table: sideTable,
                        where: .eq(Column(table: sideTable, name: "id"), .uuid(entryID))
                    )
                    purgedCount += 1
                }
            }
            // Entries whose HLC >= tombstoneHLC survive: they represent writes that
            // postdate the delete and may override it on schema-skew replay.
        }
        return purgedCount
    }
}
