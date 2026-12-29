// SQLiteTempStore.swift
//
// Where a SQLite estate keeps its temporary tables and indices
// (`EstateConfiguration.sqliteTempStore`). Only the SQLite backend reads it.

/// The `temp_store` choice a SQLite estate's connection opens with.
public enum SQLiteTempStore: Sendable, Equatable {
    /// Issues no PRAGMA: the engine keeps its compiled default. Both engines
    /// are built with `SQLITE_TEMP_STORE=2` (packages/libs/SQLCipher/Package.swift),
    /// so temporary data is already held in memory.
    case sqliteDefault
    /// Issues `PRAGMA temp_store = MEMORY` on every writable open.
    case memory
}
