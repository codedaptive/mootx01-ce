import Foundation
import LocusKit
import SubstrateML

/// One proposal pass's outcome.
public struct ConflictTunnelProposalReport: Sendable {
    /// The sweep the proposals were derived from.
    public let sweep: ConflictProjectionSweepReport
    /// TIER-1 (typed) tunnel ids proposed this pass, in sweep order.
    /// Tier-2/3 report through the fields below.
    public let proposedTunnelIDs: [String]
    /// Tier-2 (structural lexical cue) tunnel ids proposed this pass,
    /// in lane rank order.
    public let proposedTier2IDs: [String]
    /// Tier-3 (value divergence) tunnel ids proposed this pass, in lane
    /// rank order.
    public let proposedTier3IDs: [String]
    /// Findings suppressed by the dedup contract, aggregated across all
    /// three filing tiers (live-pair suppressions + decline-matrix
    /// suppressions).
    public let suppressed: Int
    /// Proven TIER-1 findings skipped because their sensitivity ceiling
    /// exceeds Elevated. Counted apart from `suppressed`: "already on
    /// the books" and "above the ceiling" are different facts, and
    /// folding the second into the first would hide the gate's activity
    /// from anyone reading the report — including from whoever has to
    /// notice it has regressed. (The lexical lanes apply the same
    /// ceiling per-endpoint INSIDE `lexicalTierScan`, before candidates
    /// exist to count — so this counter is typed-lane-only by
    /// construction.)
    public let ceilingSkipped: Int
}
