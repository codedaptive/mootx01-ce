import Foundation
import LocusKit
import SubstrateML

/// One tiered search's outcome. Deterministic for a given estate
/// state: every section is sorted on an explicit key, so retrieval
/// iteration order cannot leak into the report.
public struct TieredContradictionReport: Sendable, Equatable {
    public let mode: TieredSearchMode
    /// Per-tier sections, ALWAYS in tier order 1, 2, 3 and never
    /// interleaved — tiers are epistemic classes, and the report shape
    /// enforces that a strong tier-3 cannot outrank a weak tier-1.
    public let tier1: [TierFinding]
    public let tier2: [TierFinding]
    public let tier3: [TierFinding]
    public let tier1Counts: TierLaneCounts
    public let tier2Counts: TierLaneCounts
    public let tier3Counts: TierLaneCounts
    public let diagnostics: TieredSearchDiagnostics

    /// Section accessor keyed by tier (the sections themselves stay
    /// explicit fields so the 1-2-3 ordering is structural, not a
    /// dictionary-iteration accident).
    public func findings(for tier: ContradictionTier) -> [TierFinding] {
        switch tier {
        case .typedProven: return tier1
        case .lexicalStructural: return tier2
        case .lexicalValue: return tier3
        }
    }

    public func counts(for tier: ContradictionTier) -> TierLaneCounts {
        switch tier {
        case .typedProven: return tier1Counts
        case .lexicalStructural: return tier2Counts
        case .lexicalValue: return tier3Counts
        }
    }

    static func empty(mode: TieredSearchMode) -> TieredContradictionReport {
        TieredContradictionReport(
            mode: mode, tier1: [], tier2: [], tier3: [],
            tier1Counts: .zero, tier2Counts: .zero, tier3Counts: .zero,
            diagnostics: .empty)
    }
}
