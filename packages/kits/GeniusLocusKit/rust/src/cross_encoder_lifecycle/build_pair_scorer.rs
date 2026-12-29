// EstateCoordinator::build_pair_scorer: builds a scorer from a checked model directory on a lane's unit.

#[cfg(feature = "cross-encoder")]
use std::sync::Arc;

#[cfg(feature = "cross-encoder")]
use corpus_kit::encoder::{CrossEncoderProfile, PairScorer};

use crate::coordinator::EstateCoordinator;
#[cfg(feature = "cross-encoder")]
use crate::encoder_compute_units::EncoderLane;

impl EstateCoordinator {
    #[cfg(feature = "cross-encoder")]
    pub(super) fn build_pair_scorer(
        &self,
        directory: &std::path::Path,
        profile: &CrossEncoderProfile,
        lane: EncoderLane,
    ) -> Result<Arc<dyn PairScorer>, String> {
        let unit = self.encoder_compute_units().unit_for(lane);
        if let Some(maker) = self.pair_scorer_maker.borrow().as_ref() {
            return maker(profile, unit, directory).map_err(|e| format!("{e}"));
        }
        let loaded = match &self.runtime_accounting_context {
            Some(context) => corpus_kit_providers::PairScorerFactory::make_with_runtime_accounting(profile, directory, context, unit),
            None => corpus_kit_providers::PairScorerFactory::make_with_batch(
                profile, directory, corpus_kit::encoder::DEFAULT_PAIR_BATCH_SIZE, unit),
        };
        loaded.map(|scorer| Arc::from(scorer) as Arc<dyn PairScorer>).map_err(|e| format!("{e}"))
    }
}
