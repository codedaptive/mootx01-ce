//! `EstateCoordinator::span_encoder_lane`: the shared lane state of one
//! estate's open.

use std::sync::Arc;

use super::{EstateCoordinator, EstateHandle};
use crate::span_encoder_lane_state::SpanEncoderLaneState;

impl EstateCoordinator {
    /// The span-encoder lane of `handle` for this open, made on first use.
    /// `None` when the estate's storage is not retained (closed, or never
    /// opened), so no lane outlives a close; `close` drops it with the rest
    /// of the open's encoder state.
    pub(crate) fn span_encoder_lane(&self, handle: &EstateHandle) -> Option<Arc<SpanEncoderLaneState>> {
        if !self.storages.contains_key(handle) {
            return None;
        }
        let mut lanes = self.span_encoder_lanes.borrow_mut();
        Some(Arc::clone(
            lanes.entry(*handle).or_insert_with(|| Arc::new(SpanEncoderLaneState::new(&handle.estate_uuid))),
        ))
    }
}
