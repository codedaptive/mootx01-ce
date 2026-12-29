// Over 150 lines: one struct, `Association`: its doc comment, stored properties and designated init;
// none of them can move to an extension. Its operational accessors: AssociationOperational.swift.

import Foundation

/// A graph-edge noun linking two locations in the MemPalace surface.
///
/// `Association` is the edge-shaped noun behind the `association` lexicon
/// entry (`AriaLexiconLib/Acceptance.swift`: association accepts associate,
/// mutate, expunge and recall; it accepts no capture and no withdraw). An
/// association records that two rows belong together — a statistical or
/// dreaming-derived pairing — rather than a typed semantic claim. Vector
/// similarity is the only signal that creates associations: GeniusLocusKit's
/// vector-similarity signal and the dream's associate sweep pair drawers whose
/// vectors are near neighbours and write each pair through the `associate`
/// verb (`Estate.associate`, cookbook §10.8), which any caller may also call
/// directly. This type is the durable record that verb writes. Associations
/// are on the *graph* side of the content-vs-graph
/// distinction (cookbook §9.5.1).
///
/// Association writes go through `Estate.associate` (`Estate+associate.swift`), which
/// persists them with `DrawerStore.addAssociation`.
///
/// `Association` mirrors `Tunnel` structurally — both are directional
/// edges carrying source + target endpoints (wing + room + optional
/// drawer id), three Int64 bitmap columns, and the soft-delete fields
/// (`tombstonedAt` / `removedByBatch`), with two deliberate differences:
///
/// - **No `kind`.** `Tunnel` carries a typed `TunnelKind` vocabulary in a
///   dedicated `kind_id` column; an association has no equivalent typed
///   relationship vocabulary. All association-specific semantics live in
///   the operational bitmap (`AssociationOperational.swift`): which
///   signals were seen, the decay class, and the arity.
/// - **A required `latticeAnchor`.** Cookbook §2.7 (I-16) anchors an association
///   to the lattice-midpoint of its endpoints. The anchor is stored as the same four
///   columns drawers and proposals use; `addAssociation` rejects an empty `udcCode`
///   before insert.
///
/// Conformance note: `Association` is `Equatable, Codable, Sendable` but
/// deliberately **not** `Hashable`, where `Tunnel` is. The difference is
/// the embedded `LatticeAnchor`, which is `Equatable, Codable, Sendable`
/// but not `Hashable` (see `LatticeAnchor.swift`). Synthesised `Hashable`
/// requires every stored property to be `Hashable`, so `Association`
/// cannot be `Hashable` without a hand-written conformance or widening
/// `LatticeAnchor` — neither warranted here, since nothing keys a
/// `Set`/dictionary on `Association`. This matches `Proposal`, which
/// carries the same anchor and makes the same choice.
///
/// Three Int64 bitmap columns carry the operational axes:
///
/// - `adjectiveBitmap` — the association's own cross-row adjective state
///   (state, sensitivity, exportability, trust) per cookbook §2.3, shared
///   with `Drawer` (accessors in `Drawer+AdjectiveAccessors.swift`), so bit 26
///   (`dreamingRecalcRequired`) has the same layout here. No code path sets
///   bit 26 on an association today: expunge sets it only on drawer rows. The
///   design intent (cookbook §9.5.1) is that an expunged endpoint marks its
///   associations for recalc.
/// - `operationalBitmap` — signal-sources-seen bitset, decay class, and
///   arity per cookbook §2.4 ("Association operational"). See
///   `AssociationOperational.swift`.
/// - `provenanceBitmap` — source type, channel, confirmation, confidence,
///   sensitivity per cookbook §2.5.
///
/// All three bitmaps default to `0` so a caller constructing a bare
/// association gets the safe baseline (no signals seen, decay class
/// `.pinned`, arity `.binary`) without threading every axis through the
/// call site.
public struct Association: Equatable, Codable, Sendable {

    /// Stable identifier for this association. Row identity is a UUID per
    /// cookbook I-29; this type accepts whatever id the caller supplies.
    public let id: String

    /// Wing of the source endpoint.
    public let sourceWing: String

    /// Room of the source endpoint.
    public let sourceRoom: String

    /// Drawer id at the source endpoint, when the association links a
    /// specific drawer. Nil means the room itself.
    public let sourceDrawerId: String?

    /// Wing of the target endpoint.
    public let targetWing: String

    /// Room of the target endpoint.
    public let targetRoom: String

    /// Drawer id at the target endpoint. Nil means the room itself.
    public let targetDrawerId: String?

    /// Free-form descriptor for the association. Domain-specific; LocusKit
    /// does not validate against a closed catalogue. Unlike `Tunnel`, an
    /// association carries no typed `kind` vocabulary — the operational
    /// bitmap carries its semantics — so `label` is the only human-facing
    /// annotation.
    public let label: String

    /// The association's lattice anchor — required on every row per
    /// cookbook §2.7 (I-16). An association is anchored to the
    /// lattice-midpoint of its endpoints. `udcCode` must be non-empty at
    /// storage; `addAssociation` rejects an empty anchor with
    /// `LocusKitError.invalidContent`, mirroring the capture-path guard in
    /// `Estate+capture.swift`.
    public let latticeAnchor: LatticeAnchor

    /// Cross-row adjective bitmap (state, sensitivity, exportability,
    /// trust per cookbook §2.3). Stored as a single Int64 column. Default
    /// 0 leaves every axis at its zero-value.
    public let adjectiveBitmap: Int64

    /// Per-noun operational bitmap (cookbook §2.4, association layout).
    /// Stored as a single Int64 column. Accessors in
    /// `AssociationOperational.swift` decode the signal-sources-seen
    /// bitset, decay class, and arity.
    public let operationalBitmap: Int64

    /// Provenance bitmap (cookbook §2.5). Stored as a single Int64 column.
    /// Captures source type, channel, confirmation, confidence, and
    /// sensitivity at row birth.
    public let provenanceBitmap: Int64

    /// Name of the agent or process that filed this association.
    public let addedBy: String

    /// When the association was added. TEXT ISO8601 in SQLite.
    public let filedAt: Date

    /// When this association was tombstoned, if it has been. Nil while the
    /// association is live.
    public let tombstonedAt: Date?

    /// Batch identifier used for receipt-based rollback of a tombstone.
    /// Nil unless a caller supplies a value.
    public let removedByBatch: String?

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
        latticeAnchor: LatticeAnchor,
        adjectiveBitmap: Int64 = 0,
        operationalBitmap: Int64 = 0,
        provenanceBitmap: Int64 = 0,
        addedBy: String,
        filedAt: Date,
        tombstonedAt: Date? = nil,
        removedByBatch: String? = nil
    ) {
        self.id = id
        self.sourceWing = sourceWing
        self.sourceRoom = sourceRoom
        self.sourceDrawerId = sourceDrawerId
        self.targetWing = targetWing
        self.targetRoom = targetRoom
        self.targetDrawerId = targetDrawerId
        self.label = label
        self.latticeAnchor = latticeAnchor
        self.adjectiveBitmap = adjectiveBitmap
        self.operationalBitmap = operationalBitmap
        self.provenanceBitmap = provenanceBitmap
        self.addedBy = addedBy
        self.filedAt = filedAt
        self.tombstonedAt = tombstonedAt
        self.removedByBatch = removedByBatch
    }
}
