import Foundation
import SubstrateKernel

/// A typed cross-reference between two locations in the
/// MemPalace surface.
///
/// Tunnels link wings, rooms, or specific drawers. They are
/// intentionally symmetric in spirit — a tunnel from A to B
/// implies the inverse — but stored directionally so that
/// queries can ask "what does this side know about?" without
/// scanning both endpoints. The symmetric-id contract (the canonical id is a
/// hash of the sorted endpoint pair) is documented here but not enforced at
/// this layer: the caller supplies the id.
///
/// Source and target endpoints both carry wing + room + optional
/// drawer id. A nil drawer id at either end means "the room
/// itself" — useful for room-level concepts that are not
/// anchored to any single drawer.
///
/// `tombstonedAt` is written by tunnel-tombstone operations (e.g.
/// outline-parent replacement) and filtered by active-tunnel queries.
/// `removedByBatch` is reserved: no LocusKit write path sets it.
public struct Tunnel: Equatable, Hashable, Codable, Sendable {

    /// Stable identifier. Conventionally the SHA-256 of the
    /// canonicalised endpoint pair so that A→B and B→A collapse
    /// to one row. The type accepts whatever id the caller supplies.
    public let id: String

    /// Wing of the source endpoint.
    public let sourceWing: String

    /// Room of the source endpoint.
    public let sourceRoom: String

    /// Drawer id at the source endpoint, when the tunnel
    /// targets a specific drawer. Nil means the room itself.
    public let sourceDrawerId: String?

    /// Wing of the target endpoint.
    public let targetWing: String

    /// Room of the target endpoint.
    public let targetRoom: String

    /// Drawer id at the target endpoint. Nil means the room
    /// itself.
    public let targetDrawerId: String?

    /// Free-form relationship label. Domain-specific; LocusKit
    /// does not validate against a closed catalogue.
    public let label: String

    /// Typed relationship kind from the closed spec vocabulary
    /// (Appendix A). Defaulted to `.references` so call sites that omit it
    /// stay source-compatible. The SQLite `kind_id` column persists this
    /// value; the column is declared NOT NULL with default 1 (`.references`)
    /// in `LocusKitSchema`. Distinct from `label` because `label` is
    /// free-form and `kind` is the indexed, finite vocabulary the
    /// retrieval layer dispatches on.
    public let kind: TunnelKind

    /// Cross-row adjective bitmap (state, sensitivity, exportability,
    /// trust per spec § 5.5). Stored as a single Int64 column. Default
    /// 0 leaves every axis at its zero-value (state=.active,
    /// sensitivity=.normal, exportability=.private, trust=.verbatim).
    public let adjectiveBitmap: Int64

    /// Per-noun operational bitmap (spec § 5.6, tunnel layout).
    /// Stored as a single Int64 column. Accessors in
    /// `TunnelOperational.swift` decode direction, lifecycle,
    /// origin_class, strength, and has_inverse.
    public let operationalBitmap: Int64

    /// Provenance bitmap (spec § 5.7, fixed layout). Stored as a
    /// single Int64 column. Captures source type, confirmation,
    /// confidence, channel, and sensitivity at row birth.
    public let provenanceBitmap: Int64

    /// Name of the agent or process that filed this tunnel.
    public let addedBy: String

    /// When the tunnel was added. TEXT ISO8601 in SQLite.
    public let filedAt: Date

    /// When this tunnel was tombstoned, if it has been. Written by
    /// tunnel-tombstone operations; live tunnel queries filter this field.
    public let tombstonedAt: Date?

    /// Batch identifier used for receipt-based rollback of a
    /// tombstone. Reserved: no LocusKit write path sets it.
    public let removedByBatch: String?

    /// Fractional-index ordering key for `.parent` tunnels. Siblings under the
    /// same parent sort by ascending `orderKey`. Nil for non-parent tunnel kinds.
    public let orderKey: Double?

    /// Forward-compat JSON extension slot: the nullable `ext` column, one per
    /// persistent entity. The review-ladder endorsement ledger
    /// (`TunnelReviewLedger`) is stored here as canonical JSON. Nil for tunnels
    /// that have never carried a review record. Decoded tolerantly from
    /// `.json`/`.text` read-back; unknown keys inside the JSON are preserved on
    /// rewrite.
    public let ext: String?

    /// Designated initializer.
    public init(
        id: String,
        sourceWing: String,
        sourceRoom: String,
        sourceDrawerId: String? = nil,
        targetWing: String,
        targetRoom: String,
        targetDrawerId: String? = nil,
        label: String,
        kind: TunnelKind = .references,
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        addedBy: String,
        filedAt: Date,
        tombstonedAt: Date? = nil,
        removedByBatch: String? = nil,
        orderKey: Double? = nil,
        ext: String? = nil
    ) {
        self.id = id
        self.sourceWing = sourceWing
        self.sourceRoom = sourceRoom
        self.sourceDrawerId = sourceDrawerId
        self.targetWing = targetWing
        self.targetRoom = targetRoom
        self.targetDrawerId = targetDrawerId
        self.label = label
        self.kind = kind
        self.adjectiveBitmap = adjectiveBitmap
        self.operationalBitmap = operationalBitmap
        self.provenanceBitmap = provenanceBitmap
        self.addedBy = addedBy
        self.filedAt = filedAt
        self.tombstonedAt = tombstonedAt
        self.removedByBatch = removedByBatch
        self.orderKey = orderKey
        self.ext = ext
    }
}
