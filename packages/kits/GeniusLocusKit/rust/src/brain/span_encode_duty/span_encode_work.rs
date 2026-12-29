use std::sync::Arc;

use corpus_kit::encoder::SpanEncoder;
use locus_kit::estate::Estate;
use synapsekit::VectorStore;

use crate::fact_vectors::FactVectorBatchPrep;

pub(crate) struct SpanEncodeWork {
    pub(crate) estate: Estate,
    pub(crate) store: Arc<VectorStore>,
    pub(crate) encoder: Option<Arc<dyn SpanEncoder>>,
    pub(crate) limit: usize,
    pub(crate) facts: FactVectorBatchPrep,
    pub(crate) now_millis: i64,
}
