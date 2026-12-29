//! `EstateCoordinator::provisioned_cross_encoder_limits`: The limits for `profile` at the recall
//! effort level `effort` on `handle`: each manifest key when present and a positive integer, else
//! the level's value.

use super::*;

impl EstateCoordinator {
    /// The limits for `profile` at the recall effort level `effort` on
    /// `handle`: each manifest key when present and a positive integer, else
    /// the level's value. The level's pool and head are the defaults (low is
    /// the profile's own 50 / 30); a manifest key replaces the level's value,
    /// raising pool and head up to `CrossEncoderLimits::POOL_CEILING` (so an
    /// estate can score its whole candidate pool) or lowering them, which
    /// bounds every level; spans never rise above the profile.
    pub fn provisioned_cross_encoder_limits(
        &self,
        handle: &EstateHandle,
        profile: &CrossEncoderProfile,
        effort: corpus_kit::encoder::CrossEncoderEffort,
    ) -> CrossEncoderLimits {
        let pool = self
            .positive_int_meta(handle, Self::CROSS_ENCODER_POOL_META_KEY)
            .unwrap_or(effort.pool())
            .min(CrossEncoderLimits::POOL_CEILING);
        let head = self
            .positive_int_meta(handle, Self::CROSS_ENCODER_HEAD_META_KEY)
            .unwrap_or(effort.head())
            .min(CrossEncoderLimits::POOL_CEILING);
        let spans = self
            .positive_int_meta(handle, Self::CROSS_ENCODER_SPANS_META_KEY)
            .unwrap_or(effort.spans().min(profile.spans))
            .min(profile.spans);
        CrossEncoderLimits::new(pool, head, spans)
    }
}
