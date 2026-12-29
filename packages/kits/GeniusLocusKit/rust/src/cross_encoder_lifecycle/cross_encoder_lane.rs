// CrossEncoderLane: what an estate holds for the cross encoder.

use std::path::PathBuf;
use std::sync::Arc;

use corpus_kit::encoder::PairScorer;

/// What an estate holds for the cross encoder. `Off` and `Retrying` exist only
/// with the `cross-encoder` feature: only the model check and a model load make
/// them, and a build without the feature has neither.
pub(crate) enum CrossEncoderLane {
    /// The check failed (the `cross_encoder_stage::reason` value).
    #[cfg(feature = "cross-encoder")]
    Off { reason: String },
    /// The check passed; nothing is loaded. `directory` is the checked model directory.
    Idle { directory: PathBuf },
    /// Loaded. `directory` is `None` for a scorer a host or test registered,
    /// which has nothing to reload from and is never released.
    Resident { scorer: Arc<dyn PairScorer>, directory: Option<PathBuf>, last_used_millis: i64 },
    /// A load failed; no attempt before `retry_at_millis`.
    #[cfg(feature = "cross-encoder")]
    Retrying { directory: PathBuf, failures: u32, retry_at_millis: i64 },
}
