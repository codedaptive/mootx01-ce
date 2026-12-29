// InMemoryDatasetStore+AppendRows.swift
//
// `DatasetStore.appendRows` on InMemory: one InMemory transaction per batch.

import Foundation
import PersistenceKit

extension InMemoryDatasetStore {
    func appendRows(id: UUID, rows: [[String: TypedValue]]) async throws {
        guard !rows.isEmpty else { return }
        // Validate EVERY row's keys before any mutation — the spec's
        // "rejection fails the whole operation" applies to the batch as a
        // unit, so a bad key in row N must not depend on later insert-time
        // validation to be caught.
        for row in rows {
            for key in row.keys {
                try validateSQLIdentifier(key)
            }
        }
        // Recover the declared PK column from the stored table declaration for
        // pre-sort. This matches the SQLite backend's PRAGMA table_info path —
        // both ensure rowid/internal-key assignment tracks ascending PK order.
        let tableName = datasetTableName(id)
        let pkColumn = await stateActor.pkColumnForDatasetTable(tableName)

        var sortedRows = rows
        if let pk = pkColumn {
            sortedRows.sort { a, b in
                datasetSortCompare(a[pk] ?? .null, b[pk] ?? .null) < 0
            }
        }
        // Single-transaction discipline (spec §1: appendRows is one
        // transaction): insert all rows in one InMemory transaction, so a
        // mid-batch throw (e.g. a duplicate primary key) restores the state
        // and no partial batch is ever visible. It is the same unit as
        // `InMemoryStorage.transaction`, owner included: the snapshot restore
        // replaces the whole state, so while the batch runs no other task may
        // write (its write would be erased by a restore) and the batch never
        // runs inside another task's open transaction.
        try await withInMemoryTransaction(stateActor) {
            for row in sortedRows {
                _ = try await stateActor.insertRow(table: tableName, values: row)
            }
        }
    }
}
