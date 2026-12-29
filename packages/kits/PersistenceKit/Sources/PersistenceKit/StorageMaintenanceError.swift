// StorageMaintenanceError.swift
//
// The errors of a `StorageMaintenance` pass.

import Foundation

public enum StorageMaintenanceError: Error, Equatable, Sendable {
    /// A transaction is open on the maintenance connection. VACUUM cannot
    /// run inside a transaction; the caller must retry when the estate is
    /// quiescent.
    case notQuiescent(reason: String)
    /// VACUUM rewrites the live pages into a temporary copy, so the volume
    /// needs at least the live-content size free. Preflight refuses rather
    /// than failing mid-rewrite with a half-written temp file.
    case insufficientDiskCapacity(requiredBytes: Int64, availableBytes: Int64)
    /// `shouldCancel` returned true at a phase boundary. No partial state:
    /// each phase is atomic, so a cancelled operation leaves the database
    /// exactly as the last completed phase left it.
    case cancelled(atPhase: StorageMaintenancePhase)
    /// The underlying backend operation failed.
    case backendFailure(reason: String)
}
