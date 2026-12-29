//! `EstateCoordinator::scrub_encoder_lanes`: Delete the span rows of `row_id` under every encoder
//! lane of `handle` (`encoder_lane_model_ids`).

use super::*;

impl EstateCoordinator {
    /// Delete the span rows of `row_id` under every encoder lane of `handle`
    /// (`encoder_lane_model_ids`). Fail-closed: a delete failure surfaces as
    /// `VerbError::CrossKitVectorDeleteFailed` naming the row and the lane,
    /// so the caller seals the orphan audit instead of a success. Called by
    /// `expunge` step 2 and by `run_expunge_integrity_sweep`.
    pub(crate) fn scrub_encoder_lanes(
        &self,
        handle: &EstateHandle,
        vs: &VectorStore,
        row_id: &str,
    ) -> Result<(), VerbError> {
        for model_id in self.encoder_lane_model_ids(handle) {
            vs.delete_span_vectors(row_id, &model_id).map_err(|e| {
                VerbError::CrossKitVectorDeleteFailed {
                    row_id: row_id.to_string(),
                    reason: format!("encoder lane {model_id} span delete failed: {e:?}"),
                }
            })?;
        }
        Ok(())
    }
}
