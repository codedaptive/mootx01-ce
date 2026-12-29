// SQLiteStorage+AuditTableExists.swift
//
// `Storage.auditTableExists()` on SQLite.

import PersistenceKit

extension SQLiteStorage {
    /// Whether `main` holds the `_storagekit_audit` base table; see
    /// `Storage.auditTableExists()`. Runs on the backend's own connection, as
    /// `tableExists(_:)` does: no write gate, no migration, no second connection.
    public func auditTableExists() async throws -> Bool {
        try await backend.mainHasBaseTable("_storagekit_audit")
    }
}
