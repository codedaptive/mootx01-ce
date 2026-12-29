use super::*;

impl EstateCoordinator {
    pub(super) fn log_encoder_lane_off(&self, handle: &EstateHandle, reason: &str) {
        if !self.encoder_lane_off_logged.borrow_mut().insert(*handle) {
            return;
        }
        self.encoder_lane_off_lines.set(self.encoder_lane_off_lines.get() + 1);
        eprintln!(
            "mootx01 encoder: estate {} lane off, {reason}",
            uuid_to_str(&handle.estate_uuid),
        );
    }
}
