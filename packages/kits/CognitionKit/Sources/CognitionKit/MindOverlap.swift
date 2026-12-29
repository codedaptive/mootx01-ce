import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateTypes

/// Privacy-preserving overlap of two estates. `overlap` in `[0, 1]`:
/// 1 = convergent (organized into the same fingerprint space), → 0 =
/// divergent.
public struct MindOverlap: Sendable, Equatable {
    public let overlap: Double
    /// Whether each estate met the k-anonymity floor (≥ k recalled drawers).
    /// Exact per-estate counts are not exposed, only this sufficiency signal,
    /// so no per-estate structure crosses the recipe boundary beside the
    /// DP-noised `overlap`. A `false` on either side forces `overlap` to 0,
    /// which is how insufficient data differs from a genuine 0 (divergent).
    public let aSufficient: Bool
    public let bSufficient: Bool
    public init(overlap: Double, aSufficient: Bool, bSufficient: Bool) {
        self.overlap = overlap
        self.aSufficient = aSufficient
        self.bSufficient = bSufficient
    }
}
