//! Generalized Reciprocal Rank Fusion (RRF) over an arbitrary set of
//! per-lane ranked inputs.
//!
//! Consumes the sparse types (`LaneTag`, `FusedHit`) and produces a deterministic merged
//! result list. Does NOT depend on any specific lane's implementation: vector, BM25, MaxSim,
//! and any future lane all plug in as a ranked `[(item_id, rank)]` list tagged with a `LaneTag`.
//!
//! Formula (arch spec §5.2):
//!   `fused_score(item) = Σ_lane weights[lane] · 1 / (rrf_k + rank_lane(item))`
//! where rank is 1-based (rank 1 = best hit).
//!
//! Sort order: `fused_score` DESC, then `item_id` ASC (universal
//! tie-break, retrieval algorithms reference §0.3 — smaller id wins).
//!
//! Default weights that match `HybridRecallConfiguration`:
//!   `vector_weight = 0.6`, `keyword_weight = 0.4`, `rrf_k = 60.0`
//! These are parameters — any caller may supply different values.

mod fuse;
mod fuse_scored;

pub use fuse::fuse;
pub use fuse_scored::fuse_scored;

// MARK: - Tests

#[cfg(test)]
mod tests;
