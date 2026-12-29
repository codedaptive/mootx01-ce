//! Sparse and fusion types: the canonical definitions.
//!
//!
//! - `LaneTag` — canonical enum identifying the retrieval lane that
//!   produced a score. Re-exported from SynapseKit's engine::hit so
//!   that the types are physically identical; this module is the
//!   documentation-canonical home.
//! - `ImpactPosting` — one row in a SPLADE impact list. Integer-only
//!   on the query path (quantised `i32`), never float.
//! - `SparseHit` — consumer-facing normalised score (f32).
//! - `FusedHit` — result carrier after cross-lane fusion, carrying
//!   the fused score and the per-lane breakdown.
//!
//! Add new fields here, not in a lane-local copy.

mod fused_hit;
mod impact_posting;
mod sparse_hit;

// Canonical `LaneTag` definition lives in synapsekit::engine::hit.
// Re-exported so the ports share one set of variants.
pub use synapsekit::engine::hit::LaneTag;
pub use fused_hit::FusedHit;
pub use impact_posting::ImpactPosting;
pub use sparse_hit::SparseHit;

#[cfg(test)]
mod tests;
