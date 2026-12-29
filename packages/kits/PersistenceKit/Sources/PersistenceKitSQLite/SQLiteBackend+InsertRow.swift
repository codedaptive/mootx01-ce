// SQLiteBackend+InsertRow.swift
//
// The backend's insertRow.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - Row operations

    func insertRow(table: String, values: [String: TypedValue], origin: ChangeOrigin = .local) throws -> RowHandle {
        // SQL-identifier injection guard: validate
        // the table name before it is interpolated into the INSERT statement, and
        // validate all column names from the caller-supplied `values` map before
        // they reach the INSERT column list. A name containing `"` or `;` can
        // escape double-quote delimiters and alter the query. The shared
        // `validateSQLIdentifier` (PersistenceKit core) rejects any
        // name outside `[A-Za-z_][A-Za-z0-9_]*` — one seam, no forked validator.
        try validateSQLIdentifier(table)
        for name in values.keys { try validateSQLIdentifier(name) }
        // At-rest encryption seam (mode 2/3): encrypt the content column
        // and stamp the key identifier before binding. No-op for mode 1.
        let values = try encryptedForWrite(values, table: table, config: encryptionConfig)
        // Structural content/keyID invariant (FUP-D): after the seam, a
        // content row on an encrypting estate must carry a keyID. A correct
        // encrypting insert has already become .blob + keyID here, so the
        // guard is a no-op for it; it fires only if the seam could not run.
        try assertContentKeyIDInvariant(values, table: table, config: encryptionConfig)
        let sortedKeys = values.keys.sorted()
        let cols = sortedKeys.map { "\"\($0)\"" }.joined(separator: ", ")
        let placeholders = Array(repeating: "?", count: sortedKeys.count).joined(separator: ", ")
        let sql = "INSERT INTO \(SQLQuoting.identifier(table)) (\(cols)) VALUES (\(placeholders))"
        // prepareCached: SQL for a given (table, shape) is identical across a
        // bulk loop — parse once, replay from the connection's statement cache
        // (best-practices §5; the per-row re-parse was a measured 50k-import
        // hot spot). finalize() on a cached statement resets it for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, key) in sortedKeys.enumerated() {
            try stmt.bind(values[key]!, at: Int32(i + 1))
        }
        do {
            _ = try stmt.step()
        } catch {
            if connection.lastErrorMessage.contains("UNIQUE") {
                throw StorageError.duplicateKey(table: table, key: "(unique constraint)")
            }
            throw error
        }
        let key = extractRowKey(table: table, values: values)
        // changedColumns for insert = all columns in the written row.
        notifyObservers(TableChange(
            table: table, event: .insert, rowKey: key, values: values, origin: origin,
            changedColumns: Set(values.keys)
        ))
        return RowHandle(table: table, key: key)
    }
}
