// FedOutboxEntry.swift
//
// FedOutboxEntry: one pending row of the Federation durable outbox. The
// outbox design (payload format, coalescing, confirmation) is explained in
// the FedOutboxStore.swift header.

import Foundation

// MARK: - FedOutboxEntry

/// A single pending outbound sync record in the Federation durable outbox.
///
/// Stored in the `_fed_outbox` side table managed by `FederationStateActor`.
/// The `payload` blob is a JSON-encoded `SyncRecord` — the complete wire unit
/// the push path passes to the relay transport.
///
/// There is no separate `values` blob, `column_hlcs` blob, or `event` field.
/// All three are embedded in the SyncRecord payload, which keeps the outbox
/// schema minimal.
public struct FedOutboxEntry: Sendable {
    /// Stable row identity used for per-record confirmation after successful
    /// relay delivery. Generated at append time; never reused even if the
    /// same (tableName, rowKey) is coalesced into a newer entry.
    public let id: UUID

    /// Name of the application table this change belongs to.
    /// Stored for coalescing: two entries with the same (tableName, rowKey)
    /// are candidates for newest-HLC coalescing.
    public let tableName: String

    /// UUID string of the changed application row.
    /// TEXT column per schema invariants (UUID stored as text, not blob).
    public let rowKey: String

    /// Full-width wire-format HLC for this change (`HLC.wireBytes` — 16
    /// bytes: 8 bytes physicalTime LE + 4 bytes logicalCount LE + 4 bytes
    /// nodeID LE). Used for coalescing: the entry decoding to the lower HLC
    /// is discarded when two entries share the same (tableName, rowKey).
    /// Stored in `_fed_outbox.hlc_wire`.
    public let hlcWireBytes: Data

    /// JSON-encoded SyncRecord — the complete wire unit the push path
    /// delivers to the relay. Pre-encoded at observe time so the push
    /// drain path is a straight read → batch → sign → send, with no
    /// per-record re-encoding of values or column HLCs.
    public let payload: Data

    /// ISO8601 wall-clock timestamp recorded at append time. Observability
    /// only — not used for ordering (hlcWireBytes is the ordering primitive).
    /// TEXT per schema invariants (never REAL).
    public let enqueuedAt: String

    public init(
        id: UUID,
        tableName: String,
        rowKey: String,
        hlcWireBytes: Data,
        payload: Data,
        enqueuedAt: String
    ) {
        self.id = id
        self.tableName = tableName
        self.rowKey = rowKey
        self.hlcWireBytes = hlcWireBytes
        self.payload = payload
        self.enqueuedAt = enqueuedAt
    }
}
