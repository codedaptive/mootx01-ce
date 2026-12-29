// SQLiteStorage+Geometry.swift
//
// Geometry-normalization surface operation for SQLiteStorage.
//
// Adds the `normalizeGeometry()` StorageMaintenance method. The repair sequence
// on `SQLiteBackend` is in SQLiteBackend+NormalizeGeometry.swift, and the
// module-internal `SQLiteConnection.reopenAfterGeometrySwap()` helper in
// SQLiteConnection+ReopenAfterGeometrySwap.swift.

import Foundation
import PersistenceKit

// MARK: - SQLiteStorage: normalizeGeometry (StorageMaintenance override)

extension SQLiteStorage {
    /// Delegate geometry normalization to the backend actor.
    /// Overrides the default no-op from the StorageMaintenance extension.
    public func normalizeGeometry() async throws -> GeometryNormalizationReport {
        try await backend.normalizeGeometry()
    }
}
