// conflict_projection_sweep.rs — the typed lane's orchestration.
//
// The typed lane's orchestration: project KGFacts, bucket them on the
// coordinate index, evaluate every within-bucket pair (the evaluator),
// and return one deterministic report. Retrieval proposes; typed
// constraints prove.
//
// This module is the PURE core: estate reads (all_kg_facts, all_drawers,
// all_tunnels) happen in the coordinator's `conflict_projection_sweep`
// verb seam, which also owns the epoch-millisecond → epoch-second
// conversion (KI-003). No clock, no writes, and no tunnel proposals here
// (see `propose_conflict_tunnels`).

mod conflict_cue_version;
mod conflict_finding;
mod conflict_projection_sweep_report;
mod conflict_proposal_label_prefix;
mod conflict_sweep_counts;
mod conflict_tunnel_proposal_report;
mod decline_matrix_suppresses;
mod lexical_tier_label_prefixes;
mod pair_key;
mod rejection_tier_of_label;
mod run_sweep;
mod sweep_default_bucket_cap;

pub use conflict_cue_version::CONFLICT_CUE_VERSION;
pub use conflict_finding::ConflictFinding;
pub use conflict_projection_sweep_report::ConflictProjectionSweepReport;
pub use conflict_proposal_label_prefix::CONFLICT_PROPOSAL_LABEL_PREFIX;
pub use conflict_sweep_counts::ConflictSweepCounts;
pub use conflict_tunnel_proposal_report::ConflictTunnelProposalReport;
pub use decline_matrix_suppresses::decline_matrix_suppresses;
pub use lexical_tier_label_prefixes::{TIER2_PROPOSAL_LABEL_PREFIX, TIER3_PROPOSAL_LABEL_PREFIX};
pub use pair_key::pair_key;
pub use rejection_tier_of_label::rejection_tier_of_label;
pub use run_sweep::run_sweep;
pub use sweep_default_bucket_cap::SWEEP_DEFAULT_BUCKET_CAP;

// Tests pin F06 (accepted supersession → HistoricalSuccession), planted-shape
// proven counting, F20 at the sweep level (fact order cannot change
// result identities), the sensitivity ceiling carry on both axes, and
// the per-fact keying that keeps one sensitive fact from redacting its
// drawer-mates.
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod run_sweep_tests;
#[cfg(test)]
mod fact_sensitivity_ceiling_tests;
#[cfg(test)]
mod ceiling_axes_tests;
#[cfg(test)]
mod decline_matrix_tests;
