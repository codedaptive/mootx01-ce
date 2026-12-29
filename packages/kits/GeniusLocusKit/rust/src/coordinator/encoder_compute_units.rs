//! `EstateCoordinator::encoder_compute_units`: The compute unit each encoder lane asks for.

use super::*;

impl EstateCoordinator {
    /// The compute unit each encoder lane asks for.
    pub fn encoder_compute_units(&self) -> crate::encoder_compute_units::EncoderComputeUnits {
        self.encoder_compute_units
    }
}
