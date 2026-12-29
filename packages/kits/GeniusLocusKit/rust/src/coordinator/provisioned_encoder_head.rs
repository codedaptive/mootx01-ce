//! `EstateCoordinator::provisioned_encoder_head`: `encoder_head` from the manifest, or
//! `DEFAULT_ENCODER_HEAD` when the handle is stale, the key is absent, or the value is not a
//! positive integer.

use super::*;

impl EstateCoordinator {
    /// `encoder_head` from the manifest, or `DEFAULT_ENCODER_HEAD` when the
    /// handle is stale, the key is absent, or the value is not a positive
    /// integer.
    pub fn provisioned_encoder_head(&self, handle: &EstateHandle) -> usize {
        self.positive_int_meta(handle, Self::ENCODER_HEAD_META_KEY)
            .unwrap_or(Self::DEFAULT_ENCODER_HEAD)
    }
}
