// ColumnHLCStore+Write.swift
//
// Write of the per-column HLC map for one (table, row) pair.

import Foundation
import PersistenceKit
import SubstrateTypes

extension ColumnHLCStore {

    // MARK: - Write

    /// Persist a ColumnHLCMap for a given (table, row) pair.
    ///
    /// Upserts one row per column (using the three-column PK on conflict).
    /// Existing entries for columns not in `map` are left unchanged;
    /// call `clearAll` first if you need to replace the entire map.
    ///
    /// - Parameters:
    ///   - map: The column HLC map to write. Empty map is a no-op.
    ///   - storage: PersistenceKit storage instance.
    ///   - sideTable: Name of the side table.
    ///   - tableName: Application table name.
    ///   - primaryKey: Row UUID.
    public static func writeAll(
        map: ColumnHLCMap,
        to storage: any Storage,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws {
        try await writeAll(map: map, to: storage.rowStore, sideTable: sideTable,
                            tableName: tableName, primaryKey: primaryKey)
    }

    /// Transactional variant of `writeAll(map:to:sideTable:tableName:primaryKey:)`.
    ///
    /// Callers that must commit this write atomically with the application-row
    /// value write, such as the `.fieldLevelLWW` arm of `ApplyInbound`, call this
    /// overload inside an open `storage.transaction { txn in ... }` block. Both
    /// writes then commit or roll back as one unit, so a crash cannot leave a
    /// value without its column-HLC bookkeeping, or the reverse.
    public static func writeAll(
        map: ColumnHLCMap,
        to transaction: any StorageTransaction,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws {
        try await writeAll(map: map, to: transaction.rowStore, sideTable: sideTable,
                            tableName: tableName, primaryKey: primaryKey)
    }

    /// Shared implementation. Both the `any Storage` and `any StorageTransaction`
    /// overloads above only touch `.rowStore`, so the write logic lives here once,
    /// keyed on the common `any RowStore` surface.
    ///
    /// Writes the full-width `col_hlc_wire` BLOB from `HLC.wireBytes`. The legacy
    /// `col_hlc` column is omitted from `values`. It is NOT NULL with a SQL DEFAULT
    /// of 0, so the database fills it in on INSERT. On conflict, `upsertSync` sets
    /// only the listed columns, so an existing `col_hlc` value is left untouched.
    private static func writeAll(
        map: ColumnHLCMap,
        to rowStore: any RowStore,
        sideTable: String,
        tableName: String,
        primaryKey: UUID
    ) async throws {
        guard !map.isEmpty else { return }
        for (columnName, packedHLC) in map.entries {
            let hlc = packedHLC.asHLC
            _ = try await rowStore.upsertSync(
                table: sideTable,
                values: [
                    "table_name":  .text(tableName),
                    "primary_key": .text(primaryKey.uuidString),
                    "column_name": .text(columnName),
                    "col_hlc_wire": .blob(Data(hlc.wireBytes))
                ],
                conflictColumns: ["table_name", "primary_key", "column_name"]
            )
        }
    }
}
