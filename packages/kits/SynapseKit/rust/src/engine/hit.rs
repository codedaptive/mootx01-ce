//! DenseHit — per-lane dense search result carrier.
//!
//! Carries the raw per-lane distance upward without pre-fusing, so
//! VectorMatch and RecallHit do not discard the raw score. Dense-first
//! selection and the fusion layer consume `raw_distance` directly.
//!
//! Ordering: `DenseHit`'s own `Ord` is `raw_distance` ascending (smaller
//! = closer), then `key` ascending. The engines return hits in the
//! universal (distance, vec_hash, key) order (SPEC B-6), which can differ
//! from this `Ord` on ties.

use crate::engine::key::VectorRecordKey;
use crate::engine::metric::DenseMetric;
use std::cmp::Ordering;

mod dense_hit;
mod dense_hit_ord;
mod dense_hit_partial_ord;
mod lane_tag;
#[cfg(test)]
mod tests;

pub use dense_hit::DenseHit;
pub use lane_tag::LaneTag;
