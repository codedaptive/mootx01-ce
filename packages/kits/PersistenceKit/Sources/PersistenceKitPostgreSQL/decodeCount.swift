// decodeCount.swift
//
// PostgreSQL COUNT result cell to Int64.

import PersistenceKit
@preconcurrency import PostgresNIO

/// Decode a COUNT result cell. COUNT is BIGINT and never NULL, so anything
/// else (a value that does not decode, or NULL) raises `corruptStoredValue`
/// through `decodeCell`, never reads as 0 (PERSISTENCEKIT_SPEC I-3a).
func decodeCount(_ cell: PostgresRandomAccessRow.Element, table: String, column: String) throws -> Int64 {
    guard case .int(let n) = try decodeCell(cell, type: .int, table: table, column: column) else {
        throw StorageError.corruptStoredValue(table: table, column: column,
                                              storedText: "postgres read failed: count is NULL")
    }
    return n
}
