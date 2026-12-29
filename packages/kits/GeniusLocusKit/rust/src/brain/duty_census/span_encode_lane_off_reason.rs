use crate::brain::duty_queue::DutyKind;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn span_encode_lane_off_reason(&self, handle: &EstateHandle) -> Option<String> {
        if !self.duty_prerequisite_met(handle, DutyKind::SpanEncode) {
            return None;
        }
        (self.span_encoder_lane_dead_cause(handle).is_some() || self.registered_span_encoder(handle).is_none())
            .then(|| "no encoder".to_string())
    }
}
