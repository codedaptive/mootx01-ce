// PostgreSQLBackend+DatasetQueryRows.swift
//
// PostgreSQLBackend dataset row query with projection, predicate and order.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // MARK: queryDatasetRows

    /// Column-projecting predicate query over dataset rows.
    ///
    /// Builds an explicit SELECT column list from the resolved schema, which
    /// excludes `__ds_pk` (schema-driven projection contains only user-declared
    /// columns). Schema is resolved from the actor-isolated cache; on a cache miss
    /// (process restart) it is derived from information_schema (D8) via
    /// `deriveDatasetSchema(tableName:connection:)` and the cache is populated before
    /// the main query runs. Fail closed (`StorageError.backendError`) if derivation fails.
    /// Applies predicate (parameterized via PostgreSQLPredicateCompiler) and
    /// ORDER BY (column names validated via validateSQLIdentifier). Decodes each
    /// row using the resolved ColumnDeclaration types via `decodeRow`; a value
    /// that does not decode throws `corruptStoredValue` (SPEC I-3a).
    func queryDatasetRows(
        id: UUID,
        predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        let tableName = datasetTableName(id)

        // Identifier syntax comes first (S-190, contract C2): a malformed table
        // or column name fails as `invalidIdentifier` before any connection is
        // acquired or schema is derived (schema discovery), so it never surfaces
        // as the backend error a dataset that does not exist would raise. The
        // declared-set check runs below, once the schema is resolved, before the
        // row SELECT is built. An empty or nil list
        // is a full read (S-171) and is not checked.
        if let columns, !columns.isEmpty {
            try validateProjectedColumns(table: tableName, columns: columns, declared: nil)
        }

        // Acquire the connection at the top so that the schema derivation path
        // (D8 cache miss) can reuse the same connection for the information_schema
        // queries rather than checking out a second connection from the pool.
        let conn = try await pool.acquire()
        do {
            // Schema resolution (D8): check actor-isolated cache first; on miss,
            // derive from information_schema using the already-acquired connection,
            // populate the cache, and proceed identically to the cache-hit path.
            let schema: DatasetSchema
            if let cached = datasetSchemas[tableName] {
                schema = cached
            } else {
                let derived = try await deriveDatasetSchema(tableName: tableName, connection: conn)
                datasetSchemas[tableName] = derived
                schema = derived
            }

            // Build the projection column list. When `columns` is non-nil and
            // non-empty, identifier syntax was checked at the top of this
            // function, before schema discovery; here the names are checked
            // against the resolved schema's columns, and a name the dataset does
            // not declare fails as `undeclaredColumn` (S-190), before the row
            // SELECT is built. The check passes, so every requested name is a
            // schema column and the requested subset is taken in schema order;
            // otherwise all user-declared columns are projected.
            // `__ds_pk` is never in the schema's `columns` array, so it is
            // never a declared name and is excluded by construction. The declared
            // set is always built from the schema: a dataset with no declared
            // columns has an empty set, so every projected name is refused.
            let projectedCols: [ColumnDeclaration]
            if let requested = columns, !requested.isEmpty {
                try validateProjectedColumns(
                    table: tableName, columns: requested,
                    declared: Set(schema.columns.map(\.name)))
                let requestedSet = Set(requested)
                projectedCols = schema.columns.filter { requestedSet.contains($0.name) }
            } else {
                projectedCols = schema.columns
            }
            try validateTextPredicateColumns(table: tableName, predicate: predicate) { name in
                schema.columns.first { $0.name == name }?.type
            }

            let colSelect = projectedCols.map { "\"\($0.name)\"" }.joined(separator: ", ")
            var sql = "SELECT \(colSelect) FROM \(SQLQuoting.identifier(tableName))"
            var bindings: [TypedValue] = []

            if let pred = predicate {
                // renderDatasetPredicate validates all predicate column names
                // through PostgreSQLPredicateCompiler.
                let whereSQL = try renderDatasetPredicate(pred, startIndex: 1, bindings: &bindings)
                sql += " WHERE \(whereSQL)"
            }

            if !orderBy.isEmpty {
                // Validate ORDER BY column names before interpolating into SQL.
                let parts = try orderBy.map { clause -> String in
                    try validateSQLIdentifier(clause.column.name)
                    let dir = clause.direction == .ascending ? "ASC" : "DESC"
                    // No COLLATE needed: TEXT columns carry COLLATE "C" in their
                    // column definition, so ORDER BY inherits the column collation.
                    return "\"\(clause.column.name)\" \(dir)"
                }
                sql += " ORDER BY " + parts.joined(separator: ", ")
            }

            // A negative limit means no limit and a negative offset means none,
            // as the SQLite and InMemory dataset stores read them; PostgreSQL
            // rejects `LIMIT -n` / `OFFSET -n`, so they are left out.
            if let lim = limit, lim >= 0 { sql += " LIMIT \(lim)" }
            if let off = offset, off > 0 { sql += " OFFSET \(off)" }

            let pgRows = try await conn.executeParameterized(
                sql, bindings: bindings, logger: logger
            )
            var out: [StorageRow] = []
            for try await row in pgRows {
                // decodeRow (decodeRow.swift) maps column names to
                // TypedValues using the declared ColumnType — correct for TEXT,
                // DOUBLE PRECISION, UUID, TIMESTAMPTZ, etc. The type is always
                // available (cache hit or D8 recovery above). A value that
                // does not decode throws corruptStoredValue (SPEC I-3a).
                let decoded = try decodeRow(row, columns: projectedCols, table: tableName)
                out.append(StorageRow(values: decoded))
            }
            await pool.release(conn)
            return out
        } catch {
            await pool.release(conn)
            throw error
        }
    }
}
