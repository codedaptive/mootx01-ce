// ColumnHLCStore+Clear.swift
//
// Delete of every per-column HLC entry for one (table, row) pair.

import Foundation
import PersistenceKit

extension ColumnHLCStore {

    // MARK: - Clear

    /// Delete all per-column HLC entries for a given (table, row) pair.
    ///
    /// Used when a row is hard-deleted: the column HLC side-table entries
    /// are no longer needed once the tombstone HLC is persisted in
    /// `_ck_sync_meta` / `_fed_sync_meta` (the row-grain side table guards
    /// against stale resurrects). Leaving stale column entries wastes space
    /// and could confuse a future re-insert under fieldLevelLWW. The engines'
    /// apply arms call the transactional overload below.
    ///
    /// - Parameters:
    ///   - storage: PersistenceKit storage instance.
    ///   - sideTable: Name of the side table.
    ///   - tableName: Application table name.
    ///   - primaryKey: Row UUID.
    public static func clearAll(
        from storage: any Storage,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws {
        try await clearAll(from: storage.rowStore, sideTable: sideTable,
                            tableName: tableName, primaryKey: primaryKey)
    }

    /// Transactional variant of `clearAll(from:sideTable:tableName:primaryKey:)`.
    ///
    /// The `.fieldLevelLWW` tombstone arms of CloudKit's `ApplyInbound` and of
    /// `FederationSyncEngine` call this inside the same transaction as the row
    /// hard-delete and the tombstone-HLC write. A crash between the three writes
    /// could otherwise leave column-HLC entries behind for a row that no longer
    /// exists, and those entries could confuse a later re-insert under
    /// fieldLevelLWW. Their upsert arms call it, in the same transaction as the
    /// value write, when an absent row is about to be created, so leftover
    /// entries cannot gate the new row's columns.
    public static func clearAll(
        from transaction: any StorageTransaction,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws {
        try await clearAll(from: transaction.rowStore, sideTable: sideTable,
                            tableName: tableName, primaryKey: primaryKey)
    }

    /// Shared implementation — see the `writeAll` private overload in
    /// ColumnHLCStore+Write.swift for the same rationale.
    private static func clearAll(
        from rowStore: any RowStore,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws {
        _ = try await rowStore.delete(
            table: sideTable,
            where: .and([
                .eq(Column(table: sideTable, name: "table_name"), .text(tableName)),
                .eq(Column(table: sideTable, name: "primary_key"), .text(primaryKey.uuidString))
            ])
        )
    }
}
