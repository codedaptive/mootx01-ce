// EstateCoordinator: the model check at open (activate_cross_encoder) and the check itself.

#[cfg(feature = "cross-encoder")]
use std::path::PathBuf;

#[cfg(feature = "cross-encoder")]
use corpus_kit::encoder::CrossEncoderProfile;

use crate::coordinator::EstateCoordinator;
#[cfg(feature = "cross-encoder")]
use crate::cross_encoder_stage::reason;
use crate::EstateHandle;

#[cfg(feature = "cross-encoder")]
use super::uuid_text::uuid_text;
#[cfg(feature = "cross-encoder")]
use super::CrossEncoderLane;

impl EstateCoordinator {
    /// CHECK the packaged cross encoder's model for `handle` and report the
    /// lane state now; load nothing. The check is the resolver's own
    /// integrity check (required files present, `vocab.txt` sha256 equal to
    /// the profile's pin). Idempotent: a recorded state, including a scorer a
    /// host registered, is kept, so a reopen never checks twice. A build
    /// without the `cross-encoder` feature has nothing to check and leaves
    /// the slot alone; an apply reports the capability as off. Called from
    /// `apply_provisioned_embedding_provider`, right after the span encoder
    /// activates, and by the first rerank on an estate that never opened
    /// through the encoder provider.
    pub fn activate_cross_encoder(&self, handle: &EstateHandle) {
        #[cfg(feature = "cross-encoder")]
        {
            if self.pair_scorers.borrow().contains_key(handle) {
                return;
            }
            let model_id = CrossEncoderProfile::minilm_l6().model_id;
            let lane = match self.check_cross_encoder_model() {
                Ok(directory) => {
                    eprintln!(
                        "mootx01 cross encoder: estate {} lane on ({model_id} checked, loads on first rerank)",
                        uuid_text(handle)
                    );
                    CrossEncoderLane::Idle { directory }
                }
                Err(why) => {
                    eprintln!(
                        "mootx01 cross encoder: estate {} lane off ({model_id} {why}; off until the model is installed)",
                        uuid_text(handle)
                    );
                    CrossEncoderLane::Off { reason: why }
                }
            };
            self.pair_scorers.borrow_mut().insert(*handle, lane);
        }
        #[cfg(not(feature = "cross-encoder"))]
        let _ = handle;
    }

    #[cfg(feature = "cross-encoder")]
    pub(super) fn check_cross_encoder_model(&self) -> Result<PathBuf, String> {
        let model_id = CrossEncoderProfile::minilm_l6().model_id;
        self.model_directory_resolver
            .model_dir_for(&model_id)
            .ok_or_else(|| reason::MODEL_UNAVAILABLE.to_string())
    }
}
