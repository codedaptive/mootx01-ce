//! Unit tests of `FloatBruteForceIndex`: the shared helpers here, the tests
//! in the child modules.

use super::*;
use crate::engine::metric::DenseMetric;
use crate::engine::payload::VectorPayload;
use crate::engine::seam::MetadataFilter;

fn key(item_id: &str) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, "model", "1")
}

fn fp(floats: &[f32]) -> VectorPayload {
    VectorPayload::from_f32(floats)
}

mod build_and_metrics;
mod errors_and_ties;
mod farthest;
mod filter_and_mutation;
mod header_mismatch;
