//! Test seam: turn an estate's span-encoder lane off with a given cause.
//! Compiled only under `cfg(test)` or the `test-seams` feature.

use corpus_kit::encoder::EncoderModelSpec;

use crate::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// The test-only lane-off; the shipped build never calls it. Turns the
    /// span-encoder lane of `handle` off for the rest of the open, for `spec`
    /// and `cause`, as a lane-fatal load error does
    /// (`turn_span_encoder_lane_off`).
    pub fn turn_span_encoder_lane_off_for_testing(&self, handle: &EstateHandle, spec: &EncoderModelSpec, cause: &str) {
        self.turn_span_encoder_lane_off(handle, spec, cause.to_string());
    }
}
