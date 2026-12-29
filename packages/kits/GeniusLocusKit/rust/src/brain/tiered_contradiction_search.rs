// tiered_contradiction_search.rs — tiered contradiction search.
//
// The tiered contradiction lanes and the synthesis
// assembler. One search verb (the coordinator's
// `tiered_contradiction_search` seam), two modes:
//
//   single tier N — run ONLY that tier's lane and answer its question
//     in isolation (no cross-tier dedup: a purpose-run answers its own
//     question, so a pair that is also a tier-1 proof still appears in
//     a tier-3 run).
//   synthesis (tier == None) — run all three lanes, then assemble:
//     duplicates promote to their highest tier, lower tiers backfill
//     from their over-fetch, and the three sections render in tier
//     order 1, 2, 3 — NEVER interleaved into one ranked list. Tiers
//     are epistemic classes, not score bands: a strong tier-3 lexical
//     cue never outranks a weak tier-1 typed proof.
//
// The tiers (substrate_ml `ConflictCueKind::contradiction_tier`):
//   Tier 1 — typed proof (conflict_projection_sweep ProvenContradiction;
//     no lexical score exists — ranking is endpoint recency).
//   Tier 2 — structural lexical cues (negation_asymmetry,
//     marker_revision, word_exclusion).
//   Tier 3 — lexical value divergence (value_divergence).
//
// This module is the PURE core: pair-key canonicalization, clamp and
// fetch budgets, lane ranking, and the assembler. Estate reads (the
// typed sweep, the shared hunt retrieval, hydration) happen in the
// coordinator seam. Read-and-report ONLY — no tunnel proposals, no
// writes. The WRITE half lives in the coordinator's
// `propose_conflict_tunnels` (tier-labeled filing out of the same
// lexical scan) and `endorse_tunnel` / `object_to_tunnel` (the
// review ladder), plus `brain::review_queue` for queue ranking.

mod assemble_synthesis;
mod contradiction_tier;
mod effective_top_k;
mod ordered_pair;
mod rank_and_trim_tier1;
mod rank_lexical;
mod synthesis_assembly;
mod tier_finding;
mod tier_finding_from_proven;
mod tier_lane_counts;
mod tiered_contradiction_report;
mod tiered_pair_key;
mod tiered_search_diagnostics;
mod tiered_search_mode;
mod tiered_top_k_ceiling;

pub use assemble_synthesis::assemble_synthesis;
pub use contradiction_tier::ContradictionTier;
pub use effective_top_k::effective_top_k;
pub use ordered_pair::ordered_pair;
pub use rank_and_trim_tier1::rank_and_trim_tier1;
pub use rank_lexical::rank_lexical;
pub use synthesis_assembly::SynthesisAssembly;
pub use tier_finding::TierFinding;
pub use tier_finding_from_proven::tier_finding_from_proven;
pub use tier_lane_counts::TierLaneCounts;
pub use tiered_contradiction_report::TieredContradictionReport;
pub use tiered_pair_key::tiered_pair_key;
pub use tiered_search_diagnostics::TieredSearchDiagnostics;
pub use tiered_search_mode::TieredSearchMode;
pub use tiered_top_k_ceiling::TIERED_TOP_K_CEILING;

// Pure-core tests: pinned pair-key literals, clamp and fetch budgets, lane
// ranking keys, assembler promotion / shadowing / case-crossing dedup,
// backfill exhaustion, window caps and determinism.
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod pair_key_and_budget_tests;
#[cfg(test)]
mod ranking_tests;
#[cfg(test)]
mod assembler_tests;
