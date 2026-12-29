// EstateCoordinator::bulk_pair_scorer_for: the bulk lane's own scorer while its unit differs from the recall lane's.

use std::sync::Arc;

#[cfg(feature = "cross-encoder")]
use corpus_kit::encoder::CrossEncoderProfile;
use corpus_kit::encoder::PairScorer;

use crate::coordinator::EstateCoordinator;
use crate::cross_encoder_stage::reason;
#[cfg(feature = "cross-encoder")]
use crate::encoder_compute_units::EncoderLane;
use crate::EstateHandle;

#[cfg(feature = "cross-encoder")]
use super::uuid_text::uuid_text;

impl EstateCoordinator {
    /// The bulk lane's own scorer while `encoder.bulk_compute_unit` differs
    /// from `encoder.compute_unit`: built on the first bulk request on the
    /// bulk unit and held until close (the lane is a developer-log run of many
    /// recalls, not a queue, so there is no idle point to release it at). A
    /// failed load degrades that recall and is not cached, so the next one
    /// tries again.
    pub(super) fn bulk_pair_scorer_for(&self, handle: &EstateHandle) -> Result<(Arc<dyn PairScorer>, bool), String> {
        if let Some(scorer) = self.bulk_pair_scorers.borrow().get(handle) {
            return Ok((Arc::clone(scorer), false));
        }
        #[cfg(not(feature = "cross-encoder"))]
        {
            Err(reason::CAPABILITY_OFF.to_string())
        }
        #[cfg(feature = "cross-encoder")]
        {
            let directory = self.check_cross_encoder_model()?;
            let profile = CrossEncoderProfile::minilm_l6();
            let unit = self.encoder_compute_units().unit_for(EncoderLane::Bulk);
            let scorer = self.build_pair_scorer(&directory, &profile, EncoderLane::Bulk).map_err(|why| {
                eprintln!(
                    "mootx01 cross encoder: estate {} {} bulk lane on {} unavailable ({why})",
                    uuid_text(handle),
                    profile.model_id,
                    unit.as_str()
                );
                reason::MODEL_UNAVAILABLE.to_string()
            })?;
            eprintln!(
                "{}",
                crate::encoder_placement::EncoderPlacementReport::from_placement(
                    crate::encoder_placement::EncoderPlacementKind::Cross,
                    EncoderLane::Bulk,
                    profile.model_id.clone(),
                    unit,
                    scorer.compute_placement(),
                )
                .serve_line(&handle.estate_uuid)
            );
            self.bulk_pair_scorers.borrow_mut().insert(*handle, Arc::clone(&scorer));
            Ok((scorer, true))
        }
    }
}
