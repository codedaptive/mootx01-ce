use std::path::{Path, PathBuf};
use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, PlacementUnit};

use crate::child_model_exchange::ChildModelExchange;
use crate::MootAIEncodeChannel;

pub struct ChildPairScorer {
    pub(crate) profile: CrossEncoderProfile,
    pub(crate) compute_unit: PlacementUnit,
    pub(crate) exchange: ChildModelExchange,
}

impl ChildPairScorer {
    pub fn new(profile: CrossEncoderProfile, model_directory: PathBuf, compute_unit: PlacementUnit,
               channel: Arc<dyn MootAIEncodeChannel>) -> Self {
        Self { profile, compute_unit, exchange: ChildModelExchange::new(model_directory, channel) }
    }

    pub fn model_directory(&self) -> &Path {
        self.exchange.directory()
    }

    pub fn compute_unit(&self) -> PlacementUnit {
        self.compute_unit
    }
}
