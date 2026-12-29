//! `EstateCoordinator::turn_span_encoder_lane_off`: a load's lane-fatal error
//! ends the estate's span-encoder lane for the rest of the open.

use corpus_kit::encoder::EncoderModelSpec;

use super::{EstateCoordinator, EstateHandle};

impl EstateCoordinator {
    /// Turn the span-encoder lane of `handle` off for the rest of the open,
    /// for `spec` and `cause`: the lane state records it and writes the one
    /// lane-off line, and the teardown runs at once (the bulk lanes' encoder
    /// is dropped and the recall generation bumped, `span_encoder_lane_dead_cause`).
    /// Does nothing when the estate's storage is not retained or the lane is
    /// already off.
    pub(crate) fn turn_span_encoder_lane_off(&self, handle: &EstateHandle, spec: &EncoderModelSpec, cause: String) {
        let Some(lane) = self.span_encoder_lane(handle) else { return };
        if lane.turn_off(spec, cause) {
            self.span_encoder_lane_dead_cause(handle);
        }
    }
}
