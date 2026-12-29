// SQLiteBackend+TableExists.swift
//
// The backend's table existence checks.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Whether `main.sqlite_master` holds a base table named `name`.
    ///
    /// Reads the catalog directly (`mainHasBaseTable`), so it needs no write gate
    /// and no registry entry. The lookup is `main` only (an attached shard's tables
    /// and temp tables live in other catalogs and are not seen); `type = 'table'`
    /// leaves out views, indexes and triggers of the same name. NOCASE matches how
    /// the SQLite engine resolves a table name in a read, which folds ASCII case, so
    /// `tableExists("T")` agrees with a read of `T` finding table `t`. For the
    /// same reason the reserved-prefix refusal folds ASCII case here: the
    /// lookup `_STORAGEKIT_meta` would otherwise reach the internal tables.
    func tableExists(_ name: String) throws -> Bool {
        try validateSQLIdentifier(name)
        if name.lowercased().hasPrefix(SQLiteBackend.reservedTablePrefix) {
            throw StorageError.invalidQuery(detail: "reserved table name: \(name)")
        }
        return try mainHasBaseTable(name)
    }

    package func hasNoTables() throws -> Bool {
        let stmt = try connection.prepare(
            "SELECT NOT EXISTS (SELECT 1 FROM main.sqlite_master WHERE type = 'table')")
        defer { stmt.finalize() }
        return try stmt.step() && stmt.columnInt64(0) != 0
    }
}
