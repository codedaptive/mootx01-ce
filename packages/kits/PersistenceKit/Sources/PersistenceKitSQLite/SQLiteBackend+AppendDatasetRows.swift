// SQLiteBackend+AppendDatasetRows.swift
//
// Bulk-inserting rows into a dataset table.

import Foundation
import SQLCipher
import PersistenceKit

extension SQLiteBackend {

    // MARK: appendDatasetRows

    /// Bulk-insert rows into the dataset table, optionally pre-sorted by PK.
    ///
    /// The PK column is recovered via `PRAGMA table_info` — a lightweight
    /// read-only query that returns one row per column (column index 5, `pk`,
    /// is non-zero for the PK column). Using PRAGMA avoids storing schema
    /// metadata separately and keeps `appendDatasetRows` stateless.
    ///
    /// All inserts land in one transaction (`inOneStepTransaction`): its own
    /// BEGIN IMMEDIATE..COMMIT, or a SAVEPOINT when the calling task's
    /// transaction is open. The body never awaits, so no other write can
    /// interleave; `appendRows` reaches this only through `gatedWrite`.
    func appendDatasetRows(id: UUID, rows: [[String: TypedValue]]) throws {
        guard !rows.isEmpty else { return }
        let tableName = datasetTableName(id)

        // Recover PK column via PRAGMA table_info for pre-sort.
        let pkColumn = try pkColumnForDatasetTable(tableName)

        // Pre-sort ascending by PK value when a PK column was declared, in
        // the dataset sort order (PERSISTENCEKIT_SPEC I-26, total, shared by
        // every backend and both ports). Sorting before bulk-insert gives
        // rowid values that track key order, improving range-scan locality
        // on the primary key.
        var sortedRows = rows
        if let pk = pkColumn {
            sortedRows.sort { a, b in
                datasetSortCompare(a[pk] ?? .null, b[pk] ?? .null) < 0
            }
        }

        // Single transaction, one INSERT per row using the existing insertRow
        // path (which runs identifier validation, encryption seam, and observer
        // notification internally).
        try inOneStepTransaction {
            for row in sortedRows {
                _ = try insertRow(table: tableName, values: row)
            }
        }
    }
}
