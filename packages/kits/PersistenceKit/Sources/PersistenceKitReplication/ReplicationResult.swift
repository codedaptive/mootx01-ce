// ReplicationResult.swift
//
// Internal result type for the StorageReplicator full-snapshot path.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - Internal result type

/// Internal value returned from the transaction block. Sendable, so it can
/// cross the actor boundary imposed by the @Sendable closure requirement.
struct ReplicationResult: Sendable {
    let rowsWritten: Int
    let auditEventsWritten: Int
    let blobsWritten: Int
    let hlcWatermark: HLC?
}
