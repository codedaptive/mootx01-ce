// TimingAuditEvent.swift
//
// One audit event reduced to the fields `deriveTimings` (DeriveTimings.swift) reads.

import Foundation

/// One audit event reduced to the fields the derivation reads. Constructed by
/// the caller from its audit-event type so this engine stays free of
/// storage dependencies.
public struct TimingAuditEvent: Sendable {
    public let verb: String
    /// HLC physical time, epoch milliseconds.
    public let physicalTimeMs: Int64
    /// The event's row anchor (a drawer id for capture/encodeComplete; the
    /// estate uuid for the estate-anchored markers).
    public let rowID: UUID
    /// The marker payload column ("session=<id> rows=<n>") — nil for most
    /// mutation events.
    public let reason: String?

    public init(verb: String, physicalTimeMs: Int64, rowID: UUID, reason: String?) {
        self.verb = verb
        self.physicalTimeMs = physicalTimeMs
        self.rowID = rowID
        self.reason = reason
    }
}
