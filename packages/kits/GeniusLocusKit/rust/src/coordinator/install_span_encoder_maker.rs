use super::*;

impl EstateCoordinator {
    pub fn install_span_encoder_maker(&mut self, maker: Option<crate::SpanEncoderMaker>) {
        *self.span_encoder_maker.borrow_mut() = maker;
        self.retry_lane_off_activation();
    }
}
