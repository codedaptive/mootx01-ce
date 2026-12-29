import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// Feature flags — non-exclusive set of properties a drawer may carry.
/// Lives in bits 12–23 of `Drawer.operationalBitmap` (12-bit bitset;
/// 10 named bits 12…21, plus the `vague_level` sub-field at 22–23).
/// Per cookbook §2.4; the whole operational layout is in
/// DrawerOperational.swift.
///
/// Bits 12–23: `isKeystone` (bit 17, cookbook §7.2), `isLockedZone` (bit 18,
/// reserved), `hasCurrentRepresentation` (bit 19, cookbook §2.4.1), and the vague
/// tier bits 20–23 per cookbook §2.4.2: `isVague` (bit 20), `representedByVague`
/// (bit 21), and the `vagueLevel` 2-bit sub-field (bits 22–23, read via
/// `BitField.extractField` because it is an integer, not a flag).
///
/// Bitset encoding (one bit per value), so this is an `OptionSet`
/// rather than an enum. `rawValue` is `Int64` so members compose
/// directly into the 64-bit operational bitmap with `|` and decode
/// with `&` against the field mask.
///
/// The bits above the feature region (26–32) are in
/// DrawerFeatureFlags+UpperBits.swift; `captureMask` and
/// `clearedOnContentWrite` in DrawerFeatureFlags+Masks.swift.
public struct DrawerFeatureFlags: OptionSet, Sendable, Codable {
    public let rawValue: Int64
    public init(rawValue: Int64) { self.rawValue = rawValue }

    /// Bit 12 — drawer has one or more file attachments alongside its
    /// `content` field. Attachment storage itself is out of scope.
    public static let hasAttachments = DrawerFeatureFlags(rawValue: 1 << 12)

    /// Bit 13 — drawer was captured with or carries voice audio.
    public static let hasVoice = DrawerFeatureFlags(rawValue: 1 << 13)

    /// Bit 14 — drawer was captured from or carries an image.
    public static let hasImage = DrawerFeatureFlags(rawValue: 1 << 14)

    /// Bit 15 — drawer's content contains links (URLs, citations).
    public static let hasLinks = DrawerFeatureFlags(rawValue: 1 << 15)

    /// Bit 16 — user-pinned drawer; retrieval surfaces this with
    /// elevated priority regardless of recency.
    public static let isPinned = DrawerFeatureFlags(rawValue: 1 << 16)

    /// Bit 17 — keystone drawer per cookbook §7.2.
    /// Keystones anchor a lineage/cluster and have elevated semantics
    /// in the supersession cascade and similarity-based retrieval.
    public static let isKeystone = DrawerFeatureFlags(rawValue: 1 << 17)

    /// Bit 18 — locked zone, RESERVED for the read-only lock
    /// (LOCUSKIT_SPEC § operationalBitmap bit 18). Inert: no product writer, no reader,
    /// and no sensitivity meaning. The position stays assigned because a bit is
    /// never reused. The vault-class mark is bit 30 (`isVaultClass`), not this bit.
    public static let isLockedZone = DrawerFeatureFlags(rawValue: 1 << 18)

    /// Bit 19 — retained assignment with no writer.
    ///
    /// Nothing sets this bit, and every content-clearing path still clears it.
    /// The position stays assigned because a bit is never reused; rows written
    /// before schema v19 may still carry it set.
    ///
    /// Wire value: 1 << 19 = 524288 (0x80000).
    public static let hasCurrentRepresentation = DrawerFeatureFlags(rawValue: 1 << 19)

    // ── Vague tier bits (cookbook §2.4.2) ──────────────

    /// Bit 20 — this drawer is a consolidated vague item.
    ///
    /// Set iff this drawer was synthesised by `consolidateTransactionally`
    /// from N ≥ 3 constituent episodic drawers. Clear for every ordinary
    /// drawer and every constituent (which carries `representedByVague`
    /// instead).
    ///
    /// Invariant: set only by `consolidateTransactionally`,
    /// never outside that path. The default recall tier
    /// (`.recallTier(.currentAndVague)`) includes vague items because
    /// this bit does NOT imply `representedByVague`.
    ///
    /// Wire value: 1 << 20 = 0x100000.
    public static let isVague = DrawerFeatureFlags(rawValue: 1 << 20)

    /// Bit 21 — this drawer has been absorbed into a vague item.
    ///
    /// Set on each constituent when `consolidateTransactionally` runs.
    /// The default recall tier (`.recallTier(.currentAndVague)`) excludes
    /// drawers carrying this bit — callers widening to constituents must
    /// pass `.recallTier(.all)` or `.recallTier(.currentOnly)`.
    ///
    /// Clear path (§5.3): when a vague item is expunged, `expungeGated`
    /// clears this bit on all its constituents in the same transaction.
    ///
    /// Wire value: 1 << 21 = 0x200000.
    public static let representedByVague = DrawerFeatureFlags(rawValue: 1 << 21)

    // Note: bits 22–23 hold the `vague_level` 2-bit integer sub-field.
    // That sub-field is NOT represented as an OptionSet member because
    // it is a contiguous integer (0–2), not a flag.  It is accessed via
    // the `Drawer.vagueLevel` computed property using
    // `BitField.extractField(operationalBitmap, shift: 22, width: 2)`.
    // Mask for the entire sub-field: 0xC00000.
}
