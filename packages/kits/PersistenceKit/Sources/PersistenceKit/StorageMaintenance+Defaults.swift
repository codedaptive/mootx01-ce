// StorageMaintenance+Defaults.swift
//
// The `StorageMaintenance` conveniences and default implementations.

import Foundation

extension StorageMaintenance {
    /// Convenience: run with no progress reporting and no cancellation.
    public func performMaintenance() async throws -> StorageMaintenanceReport {
        try await performMaintenance(progress: nil, shouldCancel: nil)
    }

    /// Default no-op for backends where geometry normalization is not applicable
    /// (InMemory, PostgreSQL). SQLiteStorage overrides this in SQLiteStorage+Geometry.swift.
    public func normalizeGeometry() async throws -> GeometryNormalizationReport {
        .noOp()
    }
}
