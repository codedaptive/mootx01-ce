// DerivationSyncStorage+AuditTableExists.swift
//
// Forwards the audit-table probe so the answer is the base's catalog lookup;
// the protocol default throws `featureGated("auditTableExists")`.

import PersistenceKit

extension DerivationSyncStorage {
    /// The base's answer to whether its audit table exists.
    public func auditTableExists() async throws -> Bool {
        try await base.auditTableExists()
    }
}
