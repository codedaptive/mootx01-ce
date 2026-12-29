import Foundation
import LocusKit
import SubstrateML

// MARK: - Report

/// Which question this report answers.
public enum TieredSearchMode: Sendable, Equatable {
    /// One lane ran; its section is the whole answer. No cross-tier
    /// dedup was applied.
    case single(ContradictionTier)
    /// All three lanes ran; sections were assembled with
    /// promote-to-highest-tier dedup and over-fetch backfill.
    case synthesis
}
