// UnifiedProjection.swift
//
// Deterministic current-state and asOf projection over the unified
// audit log. The projection folds entries from both storage tiers in
// HLC order; the result is a per-(tier, rowID) state snapshot the
// substrate can compare to live storage for recovery and asOf reads.
//
// Cookbook references:
//   §5.1   G-Set CRDT semantics
//   §5.3   Projection rules — last-writer-wins per field-path, HLC ordered
//   §5.5   Reconstruction from audit log
//
// Cross-tier ordering: each row lives in exactly one tier (a LocusKit
// drawer UUID and a CorpusKit chunk UUID live in different namespaces).
// Projection therefore keys by `(tier, rowID)` so a UUID collision
// across tiers — pathologically possible — does not fold one tier's
// state on top of the other.

import Foundation
import SubstrateTypes

/// Full projection across both tiers, keyed by `(tier, rowID)`.
public struct UnifiedProjection: Sendable, Equatable {

    /// Composite key. UUID alone is not enough: cross-tier collision
    /// (a LocusKit row and a CorpusKit row sharing a UUID) would collapse
    /// the two states. The composite key keeps the namespaces disjoint.
    public struct Key: Hashable, Sendable {
        public let tier: AuditTier
        public let rowID: UUID
        public init(tier: AuditTier, rowID: UUID) {
            self.tier = tier
            self.rowID = rowID
        }
    }

    public private(set) var rows: [Key: UnifiedRowProjection]

    public init(rows: [Key: UnifiedRowProjection] = [:]) {
        self.rows = rows
    }

    public var count: Int { rows.count }
    public var isEmpty: Bool { rows.isEmpty }

    /// Live (non-tombstoned) rows only. Convenience for callers that
    /// want the visible state without inspecting `withdrawn` / `expunged`
    /// per row.
    public var liveRows: [UnifiedRowProjection] {
        rows.values.filter { !$0.withdrawn && !$0.expunged }
    }

    /// All rows belonging to one tier.
    public func rows(in tier: AuditTier) -> [UnifiedRowProjection] {
        rows.values.filter { $0.tier == tier }
    }

    public subscript(key: Key) -> UnifiedRowProjection? {
        rows[key]
    }

    public func row(tier: AuditTier, rowID: UUID) -> UnifiedRowProjection? {
        rows[Key(tier: tier, rowID: rowID)]
    }
}
