// SQLiteBackend+DatasetColumnStats.swift
//
// Aggregate statistics for one dataset column.

import Foundation
import SQLCipher
import PersistenceKit

extension SQLiteBackend {

    // MARK: datasetColumnStats

    /// Compute per-column aggregate statistics for a dataset column.
    ///
    /// A single SQL query returns all five aggregates: COUNT, COUNT(DISTINCT),
    /// NULL count, MIN, and MAX. The CASE-based null count is exact even when
    /// the dataset is empty (returns 0, 0, 0, NULL, NULL).
    ///
    /// REAL column MIN/MAX returns SQLITE_FLOAT → `TypedValue.float(Double)` (f64).
    /// NULL MIN/MAX (no non-null
    /// rows) maps to `TypedValue.null`.
    func datasetColumnStats(id: UUID, column: String) throws -> ColumnStats {
        let tableName = datasetTableName(id)
        // Build the aggregate query.
        // COUNT("col") counts non-null values; COUNT(*) counts all rows.
        // Null count = total - non-null.
        // MIN/MAX return NULL when there are no non-null rows — decoded below.
        let sql = """
        SELECT
            COUNT("\(column)"),
            COUNT(DISTINCT "\(column)"),
            COUNT(*) - COUNT("\(column)"),
            MIN("\(column)"),
            MAX("\(column)")
        FROM \(SQLQuoting.identifier(tableName))
        """
        let stmt = try connection.prepare(sql)
        defer { stmt.finalize() }
        guard try stmt.step() else {
            // No rows — should not happen for a well-formed SELECT, but be safe.
            return ColumnStats(count: 0, distinctCount: 0, nullCount: 0, min: .null, max: .null)
        }
        let count = stmt.columnInt64(0)
        let distinctCount = stmt.columnInt64(1)
        let nullCount = stmt.columnInt64(2)
        // MIN/MAX: read without a schema type hint so the affinity returned by
        // SQLite drives the TypedValue case. REAL → .float(Double) (f64).
        let minVal = readAggregateValue(stmt: stmt, index: 3)
        let maxVal = readAggregateValue(stmt: stmt, index: 4)
        return ColumnStats(
            count: count,
            distinctCount: distinctCount,
            nullCount: nullCount,
            min: minVal,
            max: maxVal
        )
    }
}
