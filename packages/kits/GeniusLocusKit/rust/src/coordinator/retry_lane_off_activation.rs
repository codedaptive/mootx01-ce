use super::*;

impl EstateCoordinator {
    pub(crate) fn retry_lane_off_activation(&mut self) {
        let lane_off: Vec<EstateHandle> = self
            .registry
            .keys()
            .filter(|handle| {
                self.span_encode_lane_off_reason(handle).is_some() && self.span_encoder_lane_dead_cause(handle).is_none()
            })
            .copied()
            .collect();
        for handle in lane_off {
            self.activate_span_encoder(&handle, false);
        }
    }
}
