// PostgreSQLBackend+DatasetAppendRows.swift
//
// PostgreSQLBackend dataset bulk insert in one transaction.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // MARK: appendDatasetRows

    /// Bulk-insert rows into the dataset table in a single transaction.
    /// Empty rows are skipped; each inserted row is delivered to observers after COMMIT.
    ///
    /// Pre-sorts rows ascending by the declared PK column (when one exists)
    /// before the transaction so the identity-sequence assignment tracks key
    /// order. When no PK is declared, rows are inserted in call-site order.
    ///
    /// Acquires one connection, runs BEGIN / INSERT... / COMMIT. On error,
    /// issues ROLLBACK before releasing the connection. Both success and error
    /// paths release the connection before returning (structured release).
    func appendDatasetRows(id: UUID, rows: [[String: TypedValue]]) async throws {
        guard !rows.isEmpty else { return }
        let tableName = datasetTableName(id)
        guard let schema = datasetSchemas[tableName] else {
            throw StorageError.backendError(
                underlying: "appendDatasetRows: schema for \(tableName) not cached — "
                    + "call createDataset before appendRows"
            )
        }

        // Pre-sort ascending by PK column when one was declared.
        var sortedRows = rows
        if let pk = schema.primaryKeyColumn {
            sortedRows.sort { a, b in
                datasetSortCompare(a[pk] ?? .null, b[pk] ?? .null) < 0
            }
        }

        // Structured acquire-BEGIN-INSERT...-COMMIT-release.
        // ROLLBACK issued on any error before the structured release.
        let conn = try await pool.acquire()
        do {
            try await conn.executeSimple("BEGIN", logger: logger)
            for row in sortedRows {
                try await pgDatasetInsertRow(conn, table: tableName, row: row, logger: logger)
            }
            try await conn.executeSimple("COMMIT", logger: logger)
            for row in sortedRows where !row.isEmpty {
                observerRegistry.deliver(.row(TableChange(
                    table: tableName, event: .insert,
                    rowKey: PostgreSQLRowKey.datasetRow(rowID: row["row_id"]), values: row)))
            }
            await pool.release(conn)
        } catch {
            // Best-effort rollback. If ROLLBACK itself errors, surface the
            // original error (not the rollback error).
            try? await conn.executeSimple("ROLLBACK", logger: logger)
            await pool.release(conn)
            throw error
        }
    }
}

// MARK: - Row insert helper

/// Insert one row into a dataset table using a parameterized INSERT.
///
/// Column names are sorted (stable iteration order) for prepared-statement
/// cache reuse across rows with the same schema. Does NOT apply at-rest
/// encryption — dataset rows carry no `_content` / `_keyID` columns.
///
/// Validates each column name via `validateSQLIdentifier` before
/// interpolating into the INSERT column list.
///
/// Free function (not an actor extension method) so `appendDatasetRows` can
/// call it without capturing `self` inside a closure.
private func pgDatasetInsertRow(
    _ conn: PostgresConnection,
    table: String,
    row: [String: TypedValue],
    logger: Logger
) async throws {
    guard !row.isEmpty else { return }
    let cols = row.keys.sorted()
    for c in cols { try validateSQLIdentifier(c) }
    let colList = cols.map { "\"\($0)\"" }.joined(separator: ", ")
    let placeholders = (1...cols.count).map { "$\($0)" }.joined(separator: ", ")
    let sql = "INSERT INTO \(SQLQuoting.identifier(table)) (\(colList)) VALUES (\(placeholders))"
    let bindings = cols.map { row[$0]! }
    // `executeDrained` (PostgresConnection+Execute.swift) reads the INSERT's empty
    // result to the end, so a failure the server reports late is raised.
    try await conn.executeDrained(sql, bindings: bindings, logger: logger)
}
