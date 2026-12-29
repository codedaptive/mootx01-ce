use std::path::Path;
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, PlacementUnit, SpanEncoder};

pub type SpanEncoderMaker = Box<
    dyn Fn(&EncoderModelSpec, PlacementUnit, &Path, usize) -> Result<Arc<dyn SpanEncoder>, EncoderError> + Send + Sync,
>;
