import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

// MARK: - AssociationSignalSources

/// The set of signals that have contributed to an association, per
/// cookbook §2.4 bits 0–11 (a bitset). Each member is one independent
/// bit, and a stored value holds every member whose bit is set.
/// `Estate.associate` (cookbook §10.8) sets none, so an association it
/// writes has an empty set. Bits 10–11 are reserved.
public struct AssociationSignalSources: OptionSet, Sendable, Codable, Hashable {
    public let rawValue: Int64
    public init(rawValue: Int64) { self.rawValue = rawValue }

    /// Bit 0 — the two rows were recalled together.
    public static let coRecall = AssociationSignalSources(rawValue: 1 << 0)
    /// Bit 1 — the two rows were confirmed together.
    public static let coConfirmed = AssociationSignalSources(rawValue: 1 << 1)
    /// Bit 2 — paired by a dreaming pass.
    public static let dreamPairing = AssociationSignalSources(rawValue: 1 << 2)
    /// Bit 3 — paired by vector similarity.
    public static let vectorSimilarity = AssociationSignalSources(rawValue: 1 << 3)
    /// Bit 4 — the rows share an entity.
    public static let sharedEntity = AssociationSignalSources(rawValue: 1 << 4)
    /// Bit 5 — asserted explicitly by a human.
    public static let explicitHuman = AssociationSignalSources(rawValue: 1 << 5)
    /// Bit 6 — paired by fingerprint similarity.
    public static let fingerprintSimilarity = AssociationSignalSources(rawValue: 1 << 6)
    /// Bit 7 — the pairing crosses estates.
    public static let crossEstate = AssociationSignalSources(rawValue: 1 << 7)
    /// Bit 8 — the pairing crosses tiers.
    public static let crossTier = AssociationSignalSources(rawValue: 1 << 8)
    /// Bit 9 — derived from an action outcome.
    public static let actionOutcome = AssociationSignalSources(rawValue: 1 << 9)

    /// Mask covering the assigned bits 0–11 (bits 10–11 reserved). The
    /// accessor masks `operationalBitmap` with this so reserved or
    /// higher-axis bits never bleed into the set.
    public static let mask: Int64 = 0xFFF
}
