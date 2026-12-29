//! `layer_cap`: the neighbour cap of one layer.

use super::*;

/// Neighbour cap at layer `lc`: M0 at the base layer, M above it.
pub(super) fn layer_cap(lc: usize) -> usize {
    if lc == 0 {
        HNSW_M0
    } else {
        HNSW_M
    }
}
