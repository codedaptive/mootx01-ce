//! `EstateCoordinator::run_span_encode_batch`: One `spanEncode` cycle for `handle` (contract sheet
//! §10): the bulk lane's encoder (`span_encoder_for_lane`), the estate's VectorStore and the
//! provisioned `encoder_batch`, resolved here so the resident supplies only the handle and the
//! clock (`now_millis`, stamped on every span row).

use super::*;

impl EstateCoordinator {
    /// One `spanEncode` cycle for `handle` on the bulk lane's encoder and the provisioned
    /// `encoder_batch`; 0 at once with no vector store or while the span-encode lane is off.
    pub fn run_span_encode_batch(&mut self, handle: &EstateHandle, now_millis: i64) -> Result<i64, String> {
        let Some(store) = self.vector_stores.get(handle).cloned() else {
            return Ok(0);
        };
        if self.span_encode_lane_off_reason(handle).is_some() {
            return Ok(0);
        }
        let encoder = self.span_encoder_for_lane(handle, crate::encoder_compute_units::EncoderLane::Bulk, now_millis);
        let limit = self.provisioned_encoder_batch(handle);
        self.run_span_encode_batch_with(handle, encoder.as_deref(), &store, limit, now_millis)
    }
}
