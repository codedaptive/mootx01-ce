// SQLiteBackend+Close.swift
//
// The backend's close.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // MARK: - SQL identifier validation

    // Identifier validation is the free function `validateSQLIdentifier` in
    // PersistenceKit core (SQLIdentifierValidator.swift). That single seam is
    // shared by SQLiteBackend (row operations, table names, ORDER BY columns),
    // SQLitePredicateCompiler (predicate column names) and every other backend.
    // No per-backend copy of the rule exists.

    // MARK: - Close

    /// Close the connection. A pending synchronous restore is retried first
    /// (`settlePendingSynchronousRestoreBeforeClose`); while one stays
    /// pending SQLite's checkpoint on close is off, so the close runs no
    /// checkpoint at OFF.
    func close() {
        settlePendingSynchronousRestoreBeforeClose()
        connection.close()
    }
}
