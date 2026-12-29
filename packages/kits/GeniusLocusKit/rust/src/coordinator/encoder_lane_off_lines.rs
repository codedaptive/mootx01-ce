use super::*;

impl EstateCoordinator {
    #[cfg(any(test, feature = "test-seams"))]
    pub fn encoder_lane_off_lines(&self) -> usize {
        self.encoder_lane_off_lines.get()
    }
}
