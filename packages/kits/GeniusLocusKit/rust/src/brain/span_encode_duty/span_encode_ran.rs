use std::sync::Arc;

use corpus_kit::encoder::EncoderModelSpec;
use synapsekit::VectorStore;

use super::SpanEncodeBatchResult;
use crate::fact_vectors::{FactHalves, FactVectorBatchPrep};

pub(crate) struct SpanEncodeRan {
    pub(crate) drawers: SpanEncodeBatchResult,
    pub(crate) facts: FactVectorBatchPrep,
    pub(crate) fact_halves: Option<(FactHalves, EncoderModelSpec)>,
    pub(crate) store: Arc<VectorStore>,
}
