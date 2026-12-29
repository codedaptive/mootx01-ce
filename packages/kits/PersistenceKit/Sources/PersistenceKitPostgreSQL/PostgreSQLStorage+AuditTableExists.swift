// PostgreSQLStorage+AuditTableExists.swift
//
// `Storage.auditTableExists()` on PostgreSQL. `open` creates
// `_storagekit_audit` before the ladder (SPEC I-7, "Before the ladder"), so this
// answers `true` straight after a successful open.

import PersistenceKit

extension PostgreSQLStorage {
    public func auditTableExists() async throws -> Bool {
        try await withPostgresRedaction(pool.secretForms) { try await backend.auditTableExists() }
    }
}
