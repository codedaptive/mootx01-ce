use std::path::{Path, PathBuf};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderModelSpec, PlacementUnit};

use crate::child_model_exchange::ChildModelExchange;
use crate::MootAIEncodeChannel;

pub struct ChildSpanEncoder {
    pub(crate) spec: EncoderModelSpec,
    pub(crate) compute_unit: PlacementUnit,
    pub(crate) exchange: ChildModelExchange,
}

impl ChildSpanEncoder {
    pub fn new(spec: EncoderModelSpec, model_directory: PathBuf, compute_unit: PlacementUnit,
               channel: Arc<dyn MootAIEncodeChannel>) -> Self {
        Self { spec, compute_unit, exchange: ChildModelExchange::new(model_directory, channel) }
    }

    pub fn model_directory(&self) -> &Path {
        self.exchange.directory()
    }

    pub fn compute_unit(&self) -> PlacementUnit {
        self.compute_unit
    }
}
