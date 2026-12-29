// ReplicationError.swift
//
// Public error type for the PersistenceKitReplication module.
//
// ReplicationError is the closed error enum for this module; it
// wraps StorageError where needed but adds schema-gate failures that
// are specific to the replication primitive.

import Foundation

// MARK: - ReplicationError

/// Errors specific to the replication primitive.
public enum ReplicationError: Error, Sendable, Equatable {
    /// The source and destination schema versions differ, or their kitIDs
    /// differ. Replication refuses to auto-migrate — upgrade both estates
    /// to the same schema version before replicating.
    case schemaMismatch(sourceVersion: Int, destinationVersion: Int, sourceKitID: String, destinationKitID: String)

    /// A StorageError surfaced during source reads or destination writes.
    /// Wraps the underlying error as a string so ReplicationError stays Equatable.
    case storageFailure(detail: String)
}
