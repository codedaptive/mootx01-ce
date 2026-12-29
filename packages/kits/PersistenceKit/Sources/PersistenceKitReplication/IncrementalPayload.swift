// IncrementalPayload.swift
//
// Internal payload type for the incremental sync transaction.

import SubstrateTypes

/// Sendable payload holding dirty-row operations, whole-table reconciliations,
/// new audit events, and dirty blob operations.
struct IncrementalPayload: Sendable {
    let rowOps: [RowOp]
    let tableRescans: [TableRescan]
    let auditEvents: [AuditEvent]
    let blobOps: [BlobOp]
}
