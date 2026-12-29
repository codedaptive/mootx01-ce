//! The cross encoder's lifecycle on an estate: check at open, load at the
//! first rerank, release after an idle spell, retry after a failed load.
//! CROSSENCODER_SPEC § 5.9 owns
//! the contract and `SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json`
//! pins the three timing values below and the retry schedule they produce.
//!
//! Lane states (`CrossEncoderLaneState`): `on` (files checked; resident or
//! idle), `off` (model missing or mismatched; stays off until the next open
//! finds it installed) and `temporarily-unavailable` (files present, load
//! failed; reranking is skipped and the load retried after a growing wait).

mod activate;
mod build_pair_scorer;
mod bulk_pair_scorer_for;
mod cross_encoder_lane;
mod cross_encoder_lane_state;
mod cross_encoder_timings;
mod lane_state;
mod pair_scorer_for;
mod release_idle;
mod uuid_text;

pub(crate) use cross_encoder_lane::CrossEncoderLane;
pub use cross_encoder_lane_state::CrossEncoderLaneState;
pub use cross_encoder_timings::CrossEncoderTimings;
// ── The three timing values ──────────────────────────────────────────────
// The only place they are written. Everything else reads them through
// `CrossEncoderTimings`, whose `Default` is these constants; tests shorten
// them through `EstateCoordinator::set_cross_encoder_timings`, never by
// editing the constants. The shared fixture pins the same values in seconds.
mod cross_encoder_idle_unload_millis;
mod cross_encoder_retry_cap_millis;
mod cross_encoder_retry_start_millis;

pub use cross_encoder_idle_unload_millis::CROSS_ENCODER_IDLE_UNLOAD_MILLIS;
pub use cross_encoder_retry_cap_millis::CROSS_ENCODER_RETRY_CAP_MILLIS;
pub use cross_encoder_retry_start_millis::CROSS_ENCODER_RETRY_START_MILLIS;
