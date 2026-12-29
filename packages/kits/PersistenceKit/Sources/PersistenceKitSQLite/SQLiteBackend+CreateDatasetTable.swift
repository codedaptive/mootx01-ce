// SQLiteBackend+CreateDatasetTable.swift
//
// Creating and dropping a dataset's backing table.

import Foundation
import SQLCipher
import PersistenceKit

extension SQLiteBackend {

    // MARK: createDatasetTable

    /// Create the backing table for a dataset and any declared secondary indexes.
    ///
    /// Uses `CREATE TABLE IF NOT EXISTS` — idempotent across repeated calls.
    /// TEXT columns carry no explicit COLLATE clause: SQLite's BINARY collation
    /// (the default) is intentionally preserved for byte-order TEXT ordering.
    func createDatasetTable(
        id: UUID,
        schema: DatasetSchema,
        indexes: [DatasetIndexDeclaration]
    ) throws {
        let tableName = datasetTableName(id)

        // Build CREATE TABLE DDL from the DatasetSchema column declarations.
        // Reuses SQLiteSchema.nativeType for the type mapping so dataset columns
        // follow the same column-affinity rules as LocusKit schema tables.
        var parts: [String] = []
        for col in schema.columns {
            var line = "\(SQLQuoting.identifier(col.name)) \(SQLiteSchema.nativeType(col.type))"
            if !col.nullable { line += " NOT NULL" }
            if let dv = col.defaultValue {
                line += " DEFAULT \(SQLiteSchema.literalSQL(dv))"
            }
            parts.append(line)
        }
        if let pk = schema.primaryKeyColumn {
            // Single-column PK constraint — composite PK is out of scope (spec §1).
            parts.append("PRIMARY KEY (\(SQLQuoting.identifier(pk)))")
        }
        let createSQL = "CREATE TABLE IF NOT EXISTS \(SQLQuoting.identifier(tableName)) (\n  "
            + parts.joined(separator: ",\n  ") + "\n)"
        try connection.exec(createSQL)

        // Declare secondary indexes. Names follow the `dsi_<hex>_<col>` scheme;
        // the index name, table and column all go through `SQLQuoting.identifier`.
        for idx in indexes {
            let unique = idx.unique ? "UNIQUE " : ""
            let idxName = datasetIndexName(id, column: idx.column)
            let idxSQL = "CREATE \(unique)INDEX IF NOT EXISTS \(SQLQuoting.identifier(idxName)) "
                + "ON \(SQLQuoting.identifier(tableName)) (\(SQLQuoting.identifier(idx.column)))"
            try connection.exec(idxSQL)
        }
    }

    // MARK: dropDatasetTable

    /// Drop the dataset backing table (DROP TABLE IF EXISTS — idempotent).
    func dropDatasetTable(id: UUID) throws {
        let tableName = datasetTableName(id)
        try connection.exec("DROP TABLE IF EXISTS \(SQLQuoting.identifier(tableName))")
    }
}
