// AuditEvent.swift
//

// A single audit row. Cookbook § 5.1 (G-Set CRDT). Stored by
// GSetAuditLog under HLC ordering. Pure data; the audit gate
// that admits AuditEvents lives in SubstrateLib.

import Foundation

/// A single audit row. Cookbook § 5.1 (G-Set CRDT). Stored by
/// GSetAuditLog under HLC ordering.
public struct AuditEvent: Sendable {
    /// Stable unique identifier for this event. `AuditGate.admit` sets a
    /// deterministic content ID (SHA-256 of the wire fields), so the same
    /// mutation always carries the same ID; the init default is a fresh
    /// UUID. The compound key (eventID, hlc) gives append idempotence in
    /// PersistenceKit's AuditLog: receiving the same event twice (e.g. via
    /// sync) is a no-op.
    public let eventID: UUID
    /// Estate that owns the row the event mutates.
    public let estateUuid: UUID
    /// Row the event mutates.
    public let rowId: UUID
    /// Hybrid logical clock stamp of the mutation. Orders the log.
    public let hlc: HLC
    /// Verb name for the mutation, as supplied by the verb call site.
    public let verb: String
    /// Bitmap triple before the mutation. Nil when the writer did not
    /// capture a prior state.
    public let beforeBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)?
    /// Bitmap triple after the mutation.
    public let afterBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)
    /// Lattice anchor before the mutation. Nil when the writer did not
    /// capture a prior state.
    public let beforeLatticeAnchor: LatticeAnchor?
    /// Lattice anchor after the mutation.
    public let afterLatticeAnchor: LatticeAnchor
    /// Writer identity. The trailing list shows the known values.
    public let actor: String   // capture | mcp_agent | dreaming_daemon | actuator | ...
    /// Human-readable reason for the mutation. Threaded from the verb call
    /// site (e.g. DrawerStore.expungeGated(reason:)) through
    /// `AuditGate.admit(..., reason:)`, or set by a writer that builds its
    /// event directly, and persisted in the
    /// `reason` column of the audit table. Nil when the caller supplied no
    /// reason (the vast majority of mutations); non-nil for expunge and
    /// explicit audit annotations. Stored as TEXT, read back as-is.
    public let reason: String?

    /// Creates an event. `eventID` defaults to a fresh UUID and `reason`
    /// defaults to nil.
    public init(eventID: UUID = UUID(),
                estateUuid: UUID, rowId: UUID, hlc: HLC, verb: String,
                beforeBitmaps: (adjective: Int64, operational: Int64, provenance: Int64)?,
                afterBitmaps: (adjective: Int64, operational: Int64, provenance: Int64),
                beforeLatticeAnchor: LatticeAnchor?,
                afterLatticeAnchor: LatticeAnchor,
                actor: String,
                reason: String? = nil) {
        self.eventID = eventID
        self.estateUuid = estateUuid
        self.rowId = rowId
        self.hlc = hlc
        self.verb = verb
        self.beforeBitmaps = beforeBitmaps
        self.afterBitmaps = afterBitmaps
        self.beforeLatticeAnchor = beforeLatticeAnchor
        self.afterLatticeAnchor = afterLatticeAnchor
        self.actor = actor
        self.reason = reason
    }
}
