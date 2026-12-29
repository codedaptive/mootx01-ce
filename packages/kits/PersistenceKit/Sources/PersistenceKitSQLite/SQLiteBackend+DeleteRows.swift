// SQLiteBackend+DeleteRows.swift
//
// The backend's deleteRows.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func deleteRows(table: String, where predicate: StoragePredicate, origin: ChangeOrigin = .local) throws -> Int {
        // SQL-identifier injection guard: validate the table
        // name before interpolation. Predicate column names are validated by
        // SQLitePredicateCompiler.compile.
        try validateSQLIdentifier(table)
        try validateTextPredicate(table: table, predicate: predicate)
        // Pre-query row keys before deletion so notifications carry them.
        // The SQLiteBackend actor serializes all operations, so no interleaving
        // is possible between this SELECT and the DELETE.
        let matchedKeys = try fetchMatchingRowKeys(table: table, predicate: predicate)
        let compiled = try SQLitePredicateCompiler.compile(predicate)
        let sql = "DELETE FROM \(SQLQuoting.identifier(table)) WHERE \(compiled.sql)"
        // prepareCached: SQL for a given (table, shape) is identical across a
        // bulk loop — parse once, replay from the connection's statement cache
        // (best-practices §5; the per-row re-parse was a measured 50k-import
        // hot spot). finalize() on a cached statement resets it for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in compiled.bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }
        _ = try stmt.step()
        let changes = Int(sqlite3_changes(connection.handle))
        for key in matchedKeys {
            // changedColumns for delete = nil. Column-level information is not
            // meaningful on a tombstone; consumers use the rowKey only.
            notifyObservers(TableChange(
                table: table, event: .delete, rowKey: key, values: nil, origin: origin,
                changedColumns: nil
            ))
        }
        return changes
    }
}
