// PostgreSQLRowStore+Upsert.swift
//
// PostgreSQLRowStore upsert.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        // SQL-identifier injection guard: validate the table
        // name, all value-map column names, and the conflict-column list before
        // interpolating into the INSERT … ON CONFLICT … DO UPDATE SQL.
        try validateSQLIdentifier(table)
        for name in values.keys { try validateSQLIdentifier(name) }
        for name in conflictColumns { try validateSQLIdentifier(name) }
        // At-rest encryption seam (Mode 2 / RowEncryption): seal this table's
        // protected columns and stamp the keyID before binding, matching
        // insert and update. Snapshot replication upserts plaintext drawer rows,
        // so this write must seal them under the destination estate's key.
        let values = try encryptedForWrite(values, table: table, config: backend.encryptionConfig)
        // Structural safety net beneath the seam: after sealing, protected
        // text can only remain if the seam could not run.
        try assertContentKeyIDInvariant(values, table: table, config: backend.encryptionConfig)
        let cols = Array(values.keys).sorted()
        let placeholders = (1...cols.count).map { "$\($0)" }.joined(separator: ", ")
        let colList = cols.map { "\"\($0)\"" }.joined(separator: ", ")
        let conflictList = conflictColumns.map { "\"\($0)\"" }.joined(separator: ", ")
        let updateSets = cols
            .filter { !conflictColumns.contains($0) }
            .map { "\"\($0)\" = EXCLUDED.\"\($0)\"" }
            .joined(separator: ", ")
        let onConflict: String
        if conflictColumns.isEmpty {
            onConflict = ""
        } else if updateSets.isEmpty {
            onConflict = "ON CONFLICT (\(conflictList)) DO NOTHING"
        } else {
            onConflict = "ON CONFLICT (\(conflictList)) DO UPDATE SET \(updateSets)"
        }
        let insert = "INSERT INTO \(SQLQuoting.identifier(table)) (\(colList))"
        let schema = await backend.schemaDeclaration
        let bindings = cols.map { c in
            Self.bindValue(schema: schema, table: table, column: c, value: values[c]!, config: backend.encryptionConfig)
        }
        let pk = await backend.primaryKey(for: table)
        let insertedKey = PostgreSQLRowKey.inserted(
            primaryKey: pk, columns: await backend.columns(for: table), values: values)
        let needsStoredKey = pk.isEmpty && !conflictColumns.isEmpty
            && PostgreSQLRowKey.returned(primaryKey: [], columns: [], value: values["row_id"] ?? .null) == nil
        return try await withConnection { conn in
            let sql: String
            if needsStoredKey {
                let keyColumn = try await backend.mutationKeyColumn(for: table, connection: conn)
                let storedKey = keyColumn.map(SQLQuoting.identifier) ?? "NULL::text"
                let match = conflictColumns.map { column in
                    guard let index = cols.firstIndex(of: column) else { return "FALSE" }
                    return "\(SQLQuoting.identifier(column)) = $\(index + 1)"
                }.joined(separator: " AND ")
                let returnedKey = cols.contains("row_id")
                    ? "(SELECT \"_pk_row_id\" FROM \"_pk_existing\")"
                    : "\"_pk_written\".\"_pk_row_id\""
                // The CTE locks snapshot-visible pre-write identity for A2 and
                // distinguishes an R1 hit from an insert. COUNT supplies one input
                // row even without a match and orders the read before ON CONFLICT.
                // An omitted row_id is not in SET, so RETURNING gives its stored
                // value even for a conflict committed after the snapshot or via a
                // default. Its decodable key does not depend on the CTE (K-589).
                // Residual: under READ COMMITTED, a hit committed after the snapshot
                // whose post-write row_id does not decode (R1 or A2) is read as an
                // insert. PostgreSQL 18 RETURNING old.* would close it; ruling open (BUG K-638).
                sql = """
                    WITH "_pk_existing" AS MATERIALIZED (
                        SELECT \(storedKey) AS "_pk_row_id" FROM \(SQLQuoting.identifier(table))
                        WHERE \(match) FOR UPDATE
                    ), "_pk_written" AS (
                        \(insert) SELECT \(placeholders)
                        FROM (SELECT COUNT(*) AS "_pk_count" FROM "_pk_existing") AS "_pk_locked"
                        WHERE "_pk_locked"."_pk_count" >= 0
                        \(onConflict) RETURNING \(storedKey) AS "_pk_row_id"
                    )
                    SELECT \(returnedKey) AS "_pk_row_id",
                           EXISTS (SELECT 1 FROM "_pk_existing") AS "_pk_exists"
                    FROM "_pk_written"
                    """
            } else {
                sql = "\(insert) VALUES (\(placeholders)) \(onConflict) RETURNING 1"
            }
            var key: RowKey? = insertedKey
            var changed = false
            // Drain before notifying: a streaming read/write failure must throw,
            // never turn into an apparently successful write with a minted key.
            for try await row in try await conn.executeParameterized(
                sql, bindings: bindings, logger: Logger(label: "pg.row.upsert")) {
                changed = true
                if needsStoredKey {
                    let cells = row.makeRandomAccess()
                    let cell = cells["_pk_row_id"]
                    let value: TypedValue
                    if cell.dataType == .uuid {
                        value = try decodeCell(cell, type: .uuid, table: table, column: "row_id")
                    } else if postgresServerTypes(readAs: .text).contains(cell.dataType) {
                        value = try decodeCell(cell, type: .text, table: table, column: "row_id")
                    } else {
                        value = .null
                    }
                    if let returnedKey = PostgreSQLRowKey.returned(primaryKey: [], columns: [], value: value) {
                        key = returnedKey
                    } else if case .bool(true) = try decodeCell(
                        cells["_pk_exists"], type: .bool, table: table, column: "_pk_exists") {
                        // An undecodable snapshot-visible hit is R1; only its
                        // handle gets a fresh mint. No hit keeps the insert rule.
                        key = nil
                    }
                }
            }
            // DO NOTHING returns no row; DO UPDATE returns one even for identical
            // values. An unkeyed hit records nothing and mints its handle (S-76).
            if changed, let key {
                backend.record(.row(TableChange(table: table, event: .update, rowKey: key, values: values)), transaction: txn)
            }
            return RowHandle(table: table, key: key ?? UUID())
        }
    }
}
