// SQLiteBackend+CountRows.swift
//
// The backend's countRows.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func countRows(table: String, where predicate: StoragePredicate?) throws -> Int {
        // SQL-identifier injection guard: validate the table
        // name before it is interpolated into the COUNT query.
        try validateSQLIdentifier(table)
        try validateTextPredicate(table: table, predicate: predicate)
        var sql = "SELECT COUNT(*) FROM \(SQLQuoting.identifier(table))"
        var bindings: [TypedValue] = []
        if let predicate {
            // compile throws — predicate column names are validated
            // inside the compiler.
            let compiled = try SQLitePredicateCompiler.compile(predicate)
            sql += " WHERE \(compiled.sql)"
            bindings = compiled.bindings
        }
        // prepareCached: SQL for a given (table, shape) is identical across a
        // bulk loop — parse once, replay from the connection's statement cache
        // (best-practices §5; the per-row re-parse was a measured 50k-import
        // hot spot). finalize() on a cached statement resets it for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, v) in bindings.enumerated() {
            try stmt.bind(v, at: Int32(i + 1))
        }
        guard try stmt.step() else { return 0 }
        return Int(stmt.columnInt64(0))
    }
}
