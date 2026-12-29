// Storage+AuditTableExists.swift
//
// The protocol default of `Storage.auditTableExists()`.

public extension Storage {
    /// Default: a backend that does not override `auditTableExists` has no
    /// catalog lookup to offer.
    func auditTableExists() async throws -> Bool {
        throw StorageError.featureGated(feature: "auditTableExists")
    }
}
