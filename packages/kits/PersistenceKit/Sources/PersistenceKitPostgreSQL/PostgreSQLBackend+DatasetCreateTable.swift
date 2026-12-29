// PostgreSQLBackend+DatasetCreateTable.swift
//
// PostgreSQLBackend dataset table and index creation.

import Foundation
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    // MARK: createDatasetTable

    /// Create the backing table for a dataset and any declared secondary indexes.
    ///
    /// DDL shape — no declared PK (`schema.primaryKeyColumn == nil`):
    /// ```sql
    /// CREATE TABLE IF NOT EXISTS "ds_<hex>" (
    ///   "__ds_pk" BIGINT GENERATED ALWAYS AS IDENTITY,
    ///   "col1" TEXT COLLATE "C" NOT NULL,
    ///   "col2" DOUBLE PRECISION,
    ///   PRIMARY KEY ("__ds_pk")
    /// )
    /// ```
    ///
    /// DDL shape — declared PK "rank":
    /// ```sql
    /// CREATE TABLE IF NOT EXISTS "ds_<hex>" (
    ///   "rank" BIGINT NOT NULL,
    ///   "name" TEXT COLLATE "C",
    ///   PRIMARY KEY ("rank")
    /// )
    /// ```
    ///
    /// TEXT columns carry `COLLATE "C"` to lock byte-order ordering so ORDER BY
    /// produces identical results to SQLite's BINARY collation default and to the
    /// in-memory store's byte-order string comparison.
    ///
    /// Stores the schema in `datasetSchemas` after successful DDL so subsequent
    /// queries can decode row values with the correct column types.
    func createDatasetTable(
        id: UUID,
        schema: DatasetSchema,
        indexes: [DatasetIndexDeclaration]
    ) async throws {
        let tableName = datasetTableName(id)
        let conn = try await pool.acquire()
        defer { Task { await pool.release(conn) } }

        // Build CREATE TABLE DDL.
        var parts: [String] = []

        // When no explicit PK column is declared, add a hidden identity column.
        // `__ds_pk` is never included in SELECT column lists (the explicit
        // projection from `schema.columns` excludes it). INSERT statements
        // also omit it, so Postgres assigns sequence values automatically.
        let hasDeclaredPK = schema.primaryKeyColumn != nil
        if !hasDeclaredPK {
            parts.append("\"__ds_pk\" BIGINT GENERATED ALWAYS AS IDENTITY")
        }

        // User-declared columns. TEXT gets COLLATE "C" for collation lock.
        for col in schema.columns {
            var line = "\(SQLQuoting.identifier(col.name)) \(datasetPGTypeSQL(col.type))"
            if !col.nullable { line += " NOT NULL" }
            if let dv = col.defaultValue {
                line += " DEFAULT \(PostgreSQLSchemaEmitter.literalSQL(dv))"
            }
            parts.append(line)
        }

        // PRIMARY KEY constraint.
        if let pk = schema.primaryKeyColumn {
            parts.append("PRIMARY KEY (\(SQLQuoting.identifier(pk)))")
        } else {
            parts.append("PRIMARY KEY (\"__ds_pk\")")
        }

        let createSQL = "CREATE TABLE IF NOT EXISTS \(SQLQuoting.identifier(tableName)) (\n  "
            + parts.joined(separator: ",\n  ") + "\n)"
        try await conn.executeSimple(createSQL, logger: logger)

        // Secondary indexes. Names follow the `dsi_<hex>_<col>` scheme; the
        // index name, table and column all go through `SQLQuoting.identifier`.
        for idx in indexes {
            let unique = idx.unique ? "UNIQUE " : ""
            let idxName = datasetIndexName(id, column: idx.column)
            let idxSQL = "CREATE \(unique)INDEX IF NOT EXISTS \(SQLQuoting.identifier(idxName)) "
                + "ON \(SQLQuoting.identifier(tableName)) (\(SQLQuoting.identifier(idx.column)))"
            try await conn.executeSimple(idxSQL, logger: logger)
        }

        // Cache the schema for subsequent queryDatasetRows / datasetColumnStats.
        // Actor isolation serializes this write with all other accesses.
        datasetSchemas[tableName] = schema
    }
}
