//! `EstateCoordinator::provisioned_encoder_batch`: `encoder_batch` from the manifest, or
//! `DEFAULT_ENCODER_BATCH` when the handle is stale, the key is absent, or the value is not a
//! positive integer.

use super::*;

impl EstateCoordinator {
    /// `encoder_batch` from the manifest, or `DEFAULT_ENCODER_BATCH` when the
    /// handle is stale, the key is absent, or the value is not a positive
    /// integer.
    pub fn provisioned_encoder_batch(&self, handle: &EstateHandle) -> usize {
        self.positive_int_meta(handle, Self::ENCODER_BATCH_META_KEY)
            .unwrap_or(Self::DEFAULT_ENCODER_BATCH)
    }
}
