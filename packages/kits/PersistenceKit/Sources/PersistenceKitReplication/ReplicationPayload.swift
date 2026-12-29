// ReplicationPayload.swift
//
// Internal transfer type for the StorageReplicator full-snapshot path.

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - ReplicationPayload (internal transfer type)

/// Intermediate value holding the source snapshot captured before the
/// destination transaction opens. Sendable because all constituent types
/// are Sendable (TypedValue, AuditEvent, String, Data are all Sendable).
struct ReplicationPayload: Sendable {
    /// Per-table row snapshots. Generated columns have been filtered
    /// out from each row's values dict; the destination recomputes them.
    let tableSnapshots: [(tableName: String, primaryKey: [String], rows: [[String: TypedValue]])]
    /// All audit events from the source's _storagekit_audit table.
    let auditEvents: [AuditEvent]
    /// All blob (key, bytes) pairs from the source's _storagekit_blobs store.
    ///
    /// Captured before the destination transaction opens so the transaction
    /// duration is not inflated by blob I/O from the source. Keys are sorted
    /// for deterministic write order across repeated flush calls.
    let blobs: [(key: BlobKey, bytes: Data)]
}
