// ColumnHLCStore+Read.swift
//
// Read of the per-column HLC map for one (table, row) pair.

import Foundation
import PersistenceKit
import SubstrateTypes

extension ColumnHLCStore {

    // MARK: - Read

    /// Read the ColumnHLCMap for a given (table, row) pair.
    ///
    /// Returns all (column_name, col_hlc_wire) rows matching
    /// the given `tableName` and `primaryKey`, decoded into a
    /// ColumnHLCMap. Returns an empty map if no entries exist (first
    /// write, or the row has never been written under fieldLevelLWW).
    ///
    /// Reads the full-width `col_hlc_wire` BLOB. A row with no `col_hlc_wire`
    /// (never written, or written before the v10 migration) is skipped, as if it
    /// had never been written under fieldLevelLWW. The next incoming edit for
    /// that column then wins and writes `col_hlc_wire`.
    ///
    /// - Parameters:
    ///   - storage: PersistenceKit storage instance.
    ///   - sideTable: Name of the side table (e.g. `"_ck_sync_meta_cols"`).
    ///   - tableName: Application table name.
    ///   - primaryKey: Row UUID.
    /// - Returns: The per-column HLC map for this row, or an empty map.
    public static func readAll(
        from storage: any Storage,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws -> ColumnHLCMap {
        try await readAll(from: storage.rowStore, sideTable: sideTable,
                          tableName: tableName, primaryKey: primaryKey)
    }

    /// Transactional variant of `readAll(from:sideTable:tableName:primaryKey:)`.
    ///
    /// The `.fieldLevelLWW` upsert arms of CloudKit's `ApplyInbound` and of
    /// `FederationSyncEngine` call this inside their open
    /// `storage.transaction { txn in ... }` block, once they find the held row. The read then runs on the
    /// transaction's own connection and snapshot, so the merge decides against
    /// the same state the writes that follow commit over.
    public static func readAll(
        from transaction: any StorageTransaction,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws -> ColumnHLCMap {
        try await readAll(from: transaction.rowStore, sideTable: sideTable,
                          tableName: tableName, primaryKey: primaryKey)
    }

    /// Shared implementation — see the `writeAll` private overload in
    /// ColumnHLCStore+Write.swift for the same rationale.
    private static func readAll(
        from rowStore: any RowStore,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws -> ColumnHLCMap {
        let rows = try await rowStore.query(
            table: sideTable,
            where: .and([
                .eq(Column(table: sideTable, name: "table_name"), .text(tableName)),
                .eq(Column(table: sideTable, name: "primary_key"), .text(primaryKey.uuidString))
            ])
        )
        var entries: [String: PackedHLC] = [:]
        for row in rows {
            guard
                case .text(let columnName) = row["column_name"],
                case .blob(let wire) = row["col_hlc_wire"],
                let hlc = try? HLC(wireBytes: [UInt8](wire))
            else { continue }
            entries[columnName] = PackedHLC(hlc)
        }
        return ColumnHLCMap(entries: entries)
    }
}
