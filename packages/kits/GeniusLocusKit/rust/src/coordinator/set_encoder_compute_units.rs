//! `EstateCoordinator::set_encoder_compute_units`: The product installs the compute unit each
//! encoder lane asks for (`EncoderComputeUnits::read`) before opening estates; encoders built
//! afterwards load on those units.

use super::*;

impl EstateCoordinator {
    /// The product installs the compute unit each encoder lane asks for
    /// (`EncoderComputeUnits::read`) before opening estates; encoders built
    /// afterwards load on those units.
    pub fn set_encoder_compute_units(&mut self, units: crate::encoder_compute_units::EncoderComputeUnits) {
        self.encoder_compute_units = units;
    }
}
