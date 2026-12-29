//! Unit tests of the float table scan pieces: the shared helper here, the
//! tests in the child modules.

use super::*;
use crate::engine::FloatMetric;

fn bytes_of(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

mod distance;
mod generation_guard;
mod paging;
mod top_k;
