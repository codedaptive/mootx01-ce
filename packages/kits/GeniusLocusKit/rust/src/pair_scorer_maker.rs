use std::path::Path;
use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, PairScorer, PlacementUnit};

pub type PairScorerMaker =
    Box<dyn Fn(&CrossEncoderProfile, PlacementUnit, &Path) -> Result<Arc<dyn PairScorer>, EncoderError> + Send + Sync>;
