//! `EstateCoordinator::encoder_lane_model_ids`: Model ids whose int8 span rows must be deleted when
//! a drawer leaves `handle` on erase (`scrub_encoder_lanes`): the lanes
//! `encoder_lane_model_ids_strict` names.

use super::*;

impl EstateCoordinator {
    /// Model ids whose int8 span rows must be deleted when a drawer leaves
    /// `handle` on erase (`scrub_encoder_lanes`): the lanes
    /// `encoder_lane_model_ids_strict` names. When that read fails (the
    /// registry read failed, or the estate's storage is not retained), the
    /// registered encoder alone is the source, so erase still scrubs the
    /// live lane.
    pub(crate) fn encoder_lane_model_ids(&self, handle: &EstateHandle) -> Vec<String> {
        match self.encoder_lane_model_ids_strict(handle) {
            Ok(ids) => ids,
            Err(_) => self
                .span_encoders
                .get(handle)
                .map(|encoder| vec![encoder.spec().model_id.clone()])
                .unwrap_or_default(),
        }
    }
}
