use std::path::PathBuf;
use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, DEFAULT_PAIR_BATCH_SIZE};
use model_runtime_kit::{mootai_wire, HostedPairScorer, PairScorerLoader};

use super::{host_error, HostedScorer};
use crate::placement_unit_of::placement_unit_of;
use crate::PairScorerFactory;

pub fn pair_scorer_loader_for(profile: CrossEncoderProfile, directory: PathBuf) -> PairScorerLoader {
    mootai_wire::pair_scorer_loader(move |model, unit| {
        let scorer = PairScorerFactory::make_with_batch(&profile, &directory, DEFAULT_PAIR_BATCH_SIZE,
            placement_unit_of(unit)).map_err(|error| host_error(model, error))?;
        Ok(Arc::new(HostedScorer { model: model.into(), scorer }) as Arc<dyn HostedPairScorer>)
    })
}
