//! `EstateCoordinator::registered_span_encoder`: The `SpanEncoder` registered for `handle`, or
//! `None` when the estate was not provisioned with `"encoder"` or activation failed (see
//! `activate_span_encoder`).

use super::*;

impl EstateCoordinator {
    /// The `SpanEncoder` registered for `handle`, or `None` when the estate
    /// was not provisioned with `"encoder"` or activation failed (see
    /// `activate_span_encoder`). While the span-encoder lane is dead for this
    /// open it is a marker carrying the dead model's spec and the cause,
    /// which refuses every encode with `EncoderError::ModelDead(cause)`.
    pub fn registered_span_encoder(&self, handle: &EstateHandle) -> Option<Arc<dyn SpanEncoder>> {
        if self.span_encoder_lane_dead_cause(handle).is_some() {
            let marker = self.span_encoder_lanes.borrow().get(handle).and_then(|lane| lane.dead_marker())?;
            return Some(Arc::new(marker));
        }
        self.span_encoders.get(handle).cloned()
    }
}
