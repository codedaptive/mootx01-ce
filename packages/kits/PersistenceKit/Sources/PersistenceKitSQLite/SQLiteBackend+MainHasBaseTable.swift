// SQLiteBackend+MainHasBaseTable.swift
//
// The one catalog probe behind `tableExists`, the migrations-ledger check and
// `auditTableExists`: does `main.sqlite_master` hold a base table of this name.
// `type = 'table'` leaves out views, indexes and triggers of the same name.
// NOCASE matches how the engine resolves a table name in a read, which folds
// ASCII case. Only `main` is read: an attached shard's tables and temp tables
// live in other catalogs. The name is bound, never interpolated.

import PersistenceKit

extension SQLiteBackend {

    /// Whether `main` holds a base table named `name`. Reads the catalog only:
    /// no write gate, no registry, no name validation (callers do their own).
    /// A failed statement throws, never answers `false`.
    package func mainHasBaseTable(_ name: String) throws -> Bool {
        let stmt = try connection.prepare(
            "SELECT 1 FROM main.sqlite_master WHERE type = 'table' AND name = ?1 COLLATE NOCASE LIMIT 1")
        defer { stmt.finalize() }
        try stmt.bind(.text(name), at: 1)
        return try stmt.step()
    }
}
