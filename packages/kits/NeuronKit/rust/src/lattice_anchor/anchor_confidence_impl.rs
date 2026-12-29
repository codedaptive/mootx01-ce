// lattice_anchor/anchor_confidence_impl.rs
//
// Inherent impl of `AnchorConfidence`.

use super::AnchorConfidence;

impl AnchorConfidence {
    pub const fn raw(self) -> u8 {
        self as u8
    }
}
