// ReplicationCursor.swift
//
// Public cursor type for the PersistenceKitReplication module.
//
// ReplicationCursor carries the HLC high-water mark after a full flush.
// Callers that need §6 incremental replication use IncrementalReplicationSession
// directly — it maintains its own dirty-set and cursor bookkeeping outside
// of the StorageReplicator full-snapshot primitive.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - ReplicationCursor

/// Opaque watermark returned from replicate(). Records the maximum HLC
/// observed across all copied rows and audit events. Consumers that
/// implement §6 incremental replication store this cursor in the durable
/// backend and pass it back on the next call to resume from where the
/// last flush ended.
public struct ReplicationCursor: Sendable, Equatable {
    /// The highest HLC seen across all copied rows' timestamp/hlc columns
    /// and all copied audit events. Used as the lower-bound cursor for
    /// the §6 incremental path.
    public let hlcWatermark: HLC?

    /// Number of rows written across all tables during this run.
    public let rowsWritten: Int

    /// Number of audit events copied during this run.
    public let auditEventsWritten: Int

    /// Number of blobs copied during this run (full-snapshot only;
    /// incremental reports blob put/delete operations as blobsWritten).
    public let blobsWritten: Int

    public init(hlcWatermark: HLC?, rowsWritten: Int, auditEventsWritten: Int, blobsWritten: Int = 0) {
        self.hlcWatermark = hlcWatermark
        self.rowsWritten = rowsWritten
        self.auditEventsWritten = auditEventsWritten
        self.blobsWritten = blobsWritten
    }
}
