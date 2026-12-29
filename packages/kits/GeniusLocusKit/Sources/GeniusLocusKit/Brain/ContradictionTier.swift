import Foundation
import LocusKit
import SubstrateML

// MARK: - Tier vocabulary

/// The three epistemic classes a contradiction finding can carry.
/// Named `ContradictionTier` (not `Tier`) to avoid colliding with the
/// existing `MatrixTier`. Raw values are the wire tier numbers from
/// `ConflictCueKind.contradictionTier`.
public enum ContradictionTier: Int, Sendable, Equatable, Hashable, CaseIterable, Comparable {
    /// Tier 1 — a typed-lane proof (`conflictProjectionSweep`
    /// ProvenContradiction). The strongest class: constraints proved
    /// the conflict; no lexical score applies.
    case typedProven = 1
    /// Tier 2 — structural lexical cues (negation_asymmetry,
    /// marker_revision, word_exclusion).
    case lexicalStructural = 2
    /// Tier 3 — lexical value divergence (value_divergence).
    case lexicalValue = 3

    /// Lower tier number = higher epistemic class.
    public static func < (lhs: ContradictionTier, rhs: ContradictionTier) -> Bool {
        lhs.rawValue < rhs.rawValue
    }
}
