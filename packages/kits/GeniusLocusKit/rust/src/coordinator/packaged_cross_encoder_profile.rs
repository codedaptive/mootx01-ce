//! `EstateCoordinator::CROSS_ENCODER_POOL_META_KEY`: Manifest key: maximum candidates handed to the
//! stage.
//! `EstateCoordinator::CROSS_ENCODER_HEAD_META_KEY`: Manifest key: maximum scored candidates.
//! `EstateCoordinator::CROSS_ENCODER_SPANS_META_KEY`: Manifest key: maximum spans per scored
//! candidate.
//! `EstateCoordinator::CROSS_ENCODER_PROFILE_META_KEY`: Manifest key: the packaged profile id a
//! directive without one should mean; informational until the verb surface carries directives.
//! `EstateCoordinator::packaged_cross_encoder_profile`: The profile this build packages for
//! `profile_id`, if any.

use super::*;

impl EstateCoordinator {
    // ── Cross encoder (retrieval-time rerank stage) ───────────────────────
    //
    // The packaged profiles this
    // build knows and the per-estate manifest limits. The scorer's own
    // lifecycle (check at open, load at first rerank, idle release, retry
    // after a failed load) is `cross_encoder_lifecycle.rs`; `close` drops the
    // slot.

    /// Manifest key: maximum candidates handed to the stage.
    pub const CROSS_ENCODER_POOL_META_KEY: &str = "cross_encoder_pool";
    /// Manifest key: maximum scored candidates.
    pub const CROSS_ENCODER_HEAD_META_KEY: &str = "cross_encoder_head";
    /// Manifest key: maximum spans per scored candidate.
    pub const CROSS_ENCODER_SPANS_META_KEY: &str = "cross_encoder_spans";
    /// Manifest key: the packaged profile id a directive without one should
    /// mean; informational until the verb surface carries directives.
    pub const CROSS_ENCODER_PROFILE_META_KEY: &str = "cross_encoder_profile";

    /// The profile this build packages for `profile_id`, if any. One today.
    pub fn packaged_cross_encoder_profile(profile_id: &str) -> Option<CrossEncoderProfile> {
        let minilm = CrossEncoderProfile::minilm_l6();
        (profile_id == minilm.model_id).then_some(minilm)
    }
}
