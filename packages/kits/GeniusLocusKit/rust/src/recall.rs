
// recall.rs — GeniusLocusKit Rust scored recall type system.
//
// These types carry data shapes only. The scoring math (RRF, MMR,
// normalisation) is implemented in EstateCoordinator::recall_scored
// (coordinator/recall_scored.rs).
//
// G3 — sanctioned async/sync asymmetry: the NodeTopologyProvider trait is
// synchronous (no async runtime). Conformance compares edge output, not call
// shape.

mod glk_recall_mode;
mod glk_recall_scoring;
mod recall_evidence_path;
mod graph_cache;
mod preference_store;
mod recall_fallback_policy;
mod recall_lane;
mod recall_score_vector;
mod recall_weights;
mod recall_plan;
mod recall_hit;
mod recall_origin;
mod recall_shape;
mod glk_sub_span_scoring;
mod glk_recall_request;
mod glk_recall_result;
mod recall_union_profile;
mod union_best_mmr_body_cap_scalars;
mod union_best_mmr_shingle_budget_scalars;
mod union_best_mmr_shingles;

#[cfg(test)]
mod recall_hit_tests;

pub use glk_recall_mode::GLKRecallMode;
pub use glk_recall_scoring::GLKRecallScoring;
pub use recall_evidence_path::RecallEvidencePath;
pub use graph_cache::GraphCache;
pub use preference_store::PreferenceStore;
pub use recall_fallback_policy::RecallFallbackPolicy;
pub use recall_lane::RecallLane;
pub use recall_score_vector::RecallScoreVector;
pub use recall_weights::RecallWeights;
pub use recall_plan::RecallPlan;
pub use recall_hit::RecallHit;
pub use recall_origin::RecallOrigin;
pub use recall_shape::RecallShape;
pub use glk_sub_span_scoring::GLKSubSpanScoring;
pub use glk_recall_request::GLKRecallRequest;
pub use glk_recall_result::GLKRecallResult;
pub use recall_union_profile::RecallUnionProfile;
pub use union_best_mmr_body_cap_scalars::UNION_BEST_MMR_BODY_CAP_SCALARS;
pub use union_best_mmr_shingle_budget_scalars::UNION_BEST_MMR_SHINGLE_BUDGET_SCALARS;
pub use union_best_mmr_shingles::union_best_mmr_shingles;
