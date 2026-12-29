// PostgreSQLRowStore+Insert.swift
//
// PostgreSQLRowStore insert.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLRowStore {

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        // SQL-identifier injection guard: validate the table
        // name and all value-map column names before interpolating into the INSERT
        // statement. Uses `validateSQLIdentifier` from
        // PersistenceKit core — one seam, no forked validator.
        try validateSQLIdentifier(table)
        for name in values.keys { try validateSQLIdentifier(name) }
        // At-rest encryption seam (Mode 2 / RowEncryption): encrypt the content
        // column and stamp the keyID before binding. No-op for plaintext. The
        // structural invariant then confirms a content row carries a keyID, so
        // the seam cannot silently write unreadable plaintext content.
        let values = try encryptedForWrite(values, table: table, config: backend.encryptionConfig)
        try assertContentKeyIDInvariant(values, table: table, config: backend.encryptionConfig)
        let cols = Array(values.keys).sorted()
        let placeholders = (1...cols.count).map { "$\($0)" }.joined(separator: ", ")
        let colList = cols.map { "\"\($0)\"" }.joined(separator: ", ")
        let sql = "INSERT INTO \(SQLQuoting.identifier(table)) (\(colList)) VALUES (\(placeholders))"
        let schema = await backend.schemaDeclaration
        let bindings = cols.map { c in
            Self.bindValue(schema: schema, table: table, column: c, value: values[c]!, config: backend.encryptionConfig)
        }
        let pk = await backend.primaryKey(for: table)
        let key: RowKey = PostgreSQLRowKey.inserted(
            primaryKey: pk, columns: await backend.columns(for: table), values: values)
        try await withConnection { conn in
            try await conn.executeDrained(sql, bindings: bindings, logger: Logger(label: "pg.row.insert"))
            backend.record(.row(TableChange(table: table, event: .insert, rowKey: key, values: values)), transaction: txn)
        }
        return RowHandle(table: table, key: key)
    }
}
