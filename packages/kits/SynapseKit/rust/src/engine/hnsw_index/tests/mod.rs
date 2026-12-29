//! Unit tests of `HNSWIndex`: the shared helpers here, the tests in the
//! child modules.

use super::*;

fn make_index() -> HNSWIndex {
    HNSWIndex::new_default()
}

fn v3(x: f32, y: f32, z: f32) -> Vec<f32> {
    vec![x, y, z]
}

mod basics;
mod bulk_build_order;
mod holds_live_vector;
mod recall;
mod stored_norm;
