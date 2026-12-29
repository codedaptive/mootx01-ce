// InMemoryStateActor+HasAuditTable.swift
//
// The state read behind `InMemoryStorage.auditTableExists()`.

extension InMemoryStateActor {
    /// Whether a non-empty audit append has materialized the virtual audit
    /// table. Read-only: takes no write admission and changes nothing.
    func hasAuditTable() -> Bool {
        state.auditTableExists
    }
}
