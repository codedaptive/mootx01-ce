// SQLiteStorage+StorageMaintenance.swift
//
// SQLiteStorage's StorageMaintenance conformance.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

// MARK: - StorageMaintenance (shared-content 1.1 P5)

extension SQLiteStorage: StorageMaintenance {
    public func estimatedReclaimableBytes() async throws -> Int64 {
        try await backend.maintenanceEstimatedReclaimableBytes()
    }

    public func performMaintenance(
        progress: (@Sendable (StorageMaintenanceProgress) -> Void)?,
        shouldCancel: (@Sendable () -> Bool)?
    ) async throws -> StorageMaintenanceReport {
        try await backend.performMaintenance(progress: progress, shouldCancel: shouldCancel)
    }
}
