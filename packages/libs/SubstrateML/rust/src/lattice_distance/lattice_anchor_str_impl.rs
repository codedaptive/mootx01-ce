// lattice_distance/lattice_anchor_str_impl.rs
//
// Inherent impl of `LatticeAnchorStr`.

use super::LatticeAnchorStr;

impl LatticeAnchorStr {
    pub fn new(udc: impl Into<String>, qid: u64) -> Self {
        Self { udc: udc.into(), qid }
    }
}
