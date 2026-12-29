// PostgreSQLBackend+DatasetColumnStats.swift
//
// PostgreSQLBackend dataset per-column aggregate statistics.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // MARK: datasetColumnStats

    /// Per-column aggregate statistics: COUNT, COUNT(DISTINCT), NULL count,
    /// MIN, MAX — computed in one SQL round-trip.
    ///
    /// The column's declared ColumnType is resolved from the actor-isolated cache;
    /// on a cache miss (D8) it is derived from information_schema. MIN/MAX values
    /// are decoded using the resolved ColumnType via `decodeCell`, so DOUBLE
    /// PRECISION columns return `TypedValue.float(Double)` — f64 only, as the wire rule requires.
    /// NULL MIN/MAX (empty or all-null dataset) maps
    /// to `TypedValue.null`; a MIN/MAX the declared type cannot decode throws
    /// `corruptStoredValue` (SPEC I-3a).
    func datasetColumnStats(id: UUID, column: String) async throws -> ColumnStats {
        let tableName = datasetTableName(id)

        // Acquire connection at the top so the D8 recovery path can reuse it
        // for information_schema queries before the aggregate query.
        let conn = try await pool.acquire()
        do {
            // Schema resolution (D8): check actor-isolated cache first; on miss,
            // derive from information_schema and populate the cache.
            let schema: DatasetSchema
            if let cached = datasetSchemas[tableName] {
                schema = cached
            } else {
                let derived = try await deriveDatasetSchema(tableName: tableName, connection: conn)
                datasetSchemas[tableName] = derived
                schema = derived
            }

            guard let colDecl = schema.columns.first(where: { $0.name == column }) else {
                throw StorageError.backendError(
                    underlying: "datasetColumnStats: column \"\(column)\" not found in "
                        + "recovered schema for \(tableName)"
                )
            }

            // Single SELECT — five aggregates in one round-trip.
            // Aliased so decoding can use random-access by name.
            let sql = """
            SELECT
                COUNT("\(column)") AS cnt,
                COUNT(DISTINCT "\(column)") AS dcnt,
                COUNT(*) - COUNT("\(column)") AS ncnt,
                MIN("\(column)") AS min_val,
                MAX("\(column)") AS max_val
            FROM \(SQLQuoting.identifier(tableName))
            """

            let pgRows = try await conn.executeParameterized(
                sql, bindings: [], logger: logger
            )
            for try await row in pgRows {
                let access = row.makeRandomAccess()
                // A count that does not decode raises rather than reading as 0.
                let count = try decodeCount(access["cnt"], table: tableName, column: column)
                let distinctCount = try decodeCount(access["dcnt"], table: tableName, column: column)
                let nullCount = try decodeCount(access["ncnt"], table: tableName, column: column)
                // MIN/MAX: decoded using the recovered ColumnType so DOUBLE PRECISION
                // → TypedValue.float(Double) (f64 wire rule). The type is always
                // available (cache hit or D8 recovery above). NULL → TypedValue.null.
                let minVal = try decodeCell(access["min_val"], type: colDecl.type, table: tableName, column: column)
                let maxVal = try decodeCell(access["max_val"], type: colDecl.type, table: tableName, column: column)
                await pool.release(conn)
                return ColumnStats(
                    count: count,
                    distinctCount: distinctCount,
                    nullCount: nullCount,
                    min: minVal,
                    max: maxVal
                )
            }
            await pool.release(conn)
            // No rows returned — should not happen for a well-formed SELECT,
            // but return safe defaults rather than crashing.
            return ColumnStats(count: 0, distinctCount: 0, nullCount: 0, min: .null, max: .null)
        } catch {
            await pool.release(conn)
            throw error
        }
    }
}
