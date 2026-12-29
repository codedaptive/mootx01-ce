//! `EstateCoordinator::provision_cross_encoder_limits`: Store the three limits on the estate
//! manifest.

use super::*;

impl EstateCoordinator {
    /// Store the three limits on the estate manifest. Values above the
    /// packaged profile's maxima are stored as given and clamped on read.
    pub fn provision_cross_encoder_limits(
        &self,
        handle: &EstateHandle,
        pool: usize,
        head: usize,
        spans: usize,
    ) -> Result<(), VerbDispatchError> {
        self.set_positive_int_meta(handle, Self::CROSS_ENCODER_POOL_META_KEY, pool, "provisionCrossEncoderLimits")?;
        self.set_positive_int_meta(handle, Self::CROSS_ENCODER_HEAD_META_KEY, head, "provisionCrossEncoderLimits")?;
        self.set_positive_int_meta(handle, Self::CROSS_ENCODER_SPANS_META_KEY, spans, "provisionCrossEncoderLimits")
    }
}
