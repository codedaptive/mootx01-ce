// EstateCoordinator::pair_scorer_for: the lane's scorer at a time, loading or retrying as the lane state says.

use std::sync::Arc;

#[cfg(feature = "cross-encoder")]
use corpus_kit::encoder::CrossEncoderProfile;
use corpus_kit::encoder::PairScorer;

use crate::coordinator::EstateCoordinator;
use crate::cross_encoder_stage::reason;
use crate::encoder_compute_units::EncoderLane;
use crate::EstateHandle;

#[cfg(feature = "cross-encoder")]
use super::uuid_text::uuid_text;
use super::CrossEncoderLane;

impl EstateCoordinator {
    /// The scorer for the lane at `now_millis`, and whether THIS call loaded
    /// it (`cold_load`), or the `cross_encoder_stage::reason` the stage
    /// reports. Resident: marks it used and returns it. Idle: loads it. Off:
    /// the recorded reason. Retrying: `temporarily_unavailable` without an
    /// attempt before the retry time, a fresh attempt after it. A failed load
    /// records the next retry time (`CrossEncoderTimings::retry_wait_millis`)
    /// and prints one line.
    ///
    /// `lane` is the caller's lane: the recall lane's scorer is this
    /// lifecycle's, loaded on `encoder.compute_unit`, and the bulk lane
    /// (whole-pool cross scoring under the developer signal log) shares it
    /// while `encoder.bulk_compute_unit` matches. Otherwise the bulk lane gets
    /// its own scorer on its unit (`bulk_pair_scorer_for`), outside the
    /// lifecycle.
    pub fn pair_scorer_for(
        &self,
        handle: &EstateHandle,
        now_millis: i64,
        lane: EncoderLane,
    ) -> Result<(Arc<dyn PairScorer>, bool), String> {
        if lane == EncoderLane::Bulk && !self.encoder_compute_units().shares_one_encoder() {
            return self.bulk_pair_scorer_for(handle);
        }
        if !self.pair_scorers.borrow().contains_key(handle) {
            self.activate_cross_encoder(handle);
        }
        let mut slots = self.pair_scorers.borrow_mut();
        let (directory, failures_so_far) = match slots.get_mut(handle) {
            None => return Err(reason::CAPABILITY_OFF.to_string()),
            Some(CrossEncoderLane::Resident { scorer, last_used_millis, directory }) => {
                // A registered scorer keeps `i64::MAX` so it is never idle.
                if directory.is_some() {
                    *last_used_millis = now_millis;
                }
                return Ok((Arc::clone(scorer), false));
            }
            #[cfg(feature = "cross-encoder")]
            Some(CrossEncoderLane::Off { reason }) => return Err(reason.clone()),
            Some(CrossEncoderLane::Idle { directory }) => (directory.clone(), 0),
            #[cfg(feature = "cross-encoder")]
            Some(CrossEncoderLane::Retrying { directory, failures, retry_at_millis }) => {
                if now_millis < *retry_at_millis {
                    return Err(reason::TEMPORARILY_UNAVAILABLE.to_string());
                }
                (directory.clone(), *failures)
            }
        };
        #[cfg(not(feature = "cross-encoder"))]
        {
            let _ = (directory, failures_so_far);
            Err(reason::CAPABILITY_OFF.to_string())
        }
        #[cfg(feature = "cross-encoder")]
        {
            let profile = CrossEncoderProfile::minilm_l6();
            match self.build_pair_scorer(&directory, &profile, EncoderLane::Recall) {
                Ok(scorer) => {
                    eprintln!(
                        "mootx01 cross encoder: estate {} loaded {} ({}) from {}",
                        uuid_text(handle),
                        profile.model_id,
                        scorer.backend(),
                        directory.display()
                    );
                    // The unit it loaded on, in the serve-start line's shape.
                    eprintln!(
                        "{}",
                        crate::encoder_placement::EncoderPlacementReport::from_placement(
                            crate::encoder_placement::EncoderPlacementKind::Cross,
                            EncoderLane::Recall,
                            profile.model_id.clone(),
                            self.encoder_compute_units().unit_for(EncoderLane::Recall),
                            scorer.compute_placement(),
                        )
                        .serve_line(&handle.estate_uuid)
                    );
                    slots.insert(
                        *handle,
                        CrossEncoderLane::Resident {
                            scorer: Arc::clone(&scorer),
                            directory: Some(directory),
                            last_used_millis: now_millis,
                        },
                    );
                    Ok((scorer, true))
                }
                Err(why) => {
                    let failures = failures_so_far + 1;
                    let wait = self.cross_encoder_timings.get().retry_wait_millis(failures);
                    eprintln!(
                        "mootx01 cross encoder: estate {} {} load failed ({why}); temporarily unavailable, \
                         reranking skipped, retry in {} s (attempt {failures})",
                        uuid_text(handle),
                        profile.model_id,
                        wait / 1000
                    );
                    slots.insert(
                        *handle,
                        CrossEncoderLane::Retrying { directory, failures, retry_at_millis: now_millis.saturating_add(wait) },
                    );
                    Err(reason::TEMPORARILY_UNAVAILABLE.to_string())
                }
            }
        }
    }
}
