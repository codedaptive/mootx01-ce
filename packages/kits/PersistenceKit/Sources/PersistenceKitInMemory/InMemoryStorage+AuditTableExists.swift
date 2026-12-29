// InMemoryStorage+AuditTableExists.swift
//
// `Storage.auditTableExists()` on InMemory: the virtual audit table exists once
// a non-empty audit append has materialized it.

import PersistenceKit

extension InMemoryStorage {
    /// Whether the virtual audit table is materialized; see
    /// `Storage.auditTableExists()`. Reads state without write admission.
    public func auditTableExists() async throws -> Bool {
        await stateActor.hasAuditTable()
    }
}
