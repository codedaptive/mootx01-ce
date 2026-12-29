// decodeRow.swift
//
// PostgreSQL result row to [String: TypedValue] by declared column types.

import PersistenceKit
@preconcurrency import PostgresNIO

/// Decode a PostgresRow into a [String: TypedValue] using the declared
/// column types. Throws `corruptStoredValue` naming `table` and the column
/// when a value does not decode (`decodeCell`). Decodes exactly `columns`, so
/// a cell the SELECT did not return and a cell it returned but `columns` does
/// not name are never decoded.
func decodeRow(_ row: PostgresRow, columns: [ColumnDeclaration], table: String) throws -> [String: TypedValue] {
    var out: [String: TypedValue] = [:]
    let randomAccessRow = row.makeRandomAccess()
    for col in columns {
        // PostgresRandomAccessRow's by-name subscript is non-throwing and
        // traps on a name the row does not carry. Every caller passes the
        // declarations of the columns its own SELECT returned (a projected
        // SELECT passes only the projected ones), so every name is present.
        let cell = randomAccessRow[col.name]
        out[col.name] = try decodeCell(cell, type: col.type, table: table, column: col.name)
    }
    return out
}
