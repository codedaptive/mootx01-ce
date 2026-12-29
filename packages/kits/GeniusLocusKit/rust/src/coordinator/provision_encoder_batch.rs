//! `EstateCoordinator::provision_encoder_batch`: Store `encoder_batch` on the estate manifest.

use super::*;

impl EstateCoordinator {
    /// Store `encoder_batch` on the estate manifest.
    pub fn provision_encoder_batch(
        &self,
        handle: &EstateHandle,
        batch: usize,
    ) -> Result<(), VerbDispatchError> {
        self.set_positive_int_meta(handle, Self::ENCODER_BATCH_META_KEY, batch, "provisionEncoderBatch")
    }
}
