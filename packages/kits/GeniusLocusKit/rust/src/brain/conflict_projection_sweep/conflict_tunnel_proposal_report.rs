// `ConflictTunnelProposalReport`: one tunnel-proposal pass's outcome.

use super::ConflictProjectionSweepReport;

/// One tunnel-proposal pass's outcome.
#[derive(Debug, Clone)]
pub struct ConflictTunnelProposalReport {
    /// The sweep the proposals were derived from.
    pub sweep: ConflictProjectionSweepReport,
    /// TIER-1 (typed) tunnel ids proposed THIS pass, in sweep order.
    /// The lexical tiers report through the fields below.
    pub proposed_tunnel_ids: Vec<String>,
    /// Tier-2 (structural lexical cue) tunnel ids proposed this pass,
    /// in lane rank order.
    pub proposed_tier2_ids: Vec<String>,
    /// Tier-3 (value divergence) tunnel ids proposed this pass, in lane
    /// rank order.
    pub proposed_tier3_ids: Vec<String>,
    /// Findings suppressed by the dedup contract, aggregated across all
    /// three filing tiers (live-pair + decline-matrix suppressions).
    pub suppressed: usize,
    /// Proven TIER-1 findings skipped because their sensitivity ceiling
    /// exceeds Elevated. Counted apart from `suppressed`: "already on
    /// the books" and "above the ceiling" are different facts, and
    /// folding the second into the first would hide the gate's activity
    /// from anyone reading the report — including from whoever has to
    /// notice it has regressed. (The lexical lanes apply the same
    /// ceiling per-endpoint INSIDE the shared lexical scan, before
    /// candidates exist to count — typed-lane-only by construction.)
    pub ceiling_skipped: usize,
}
