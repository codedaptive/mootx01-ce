use std::sync::Arc;

use super::SubjectProducer;

pub(crate) struct SubjectBackfillWork {
    pub(crate) estate: locus_kit::estate::Estate,
    pub(crate) producer: Arc<dyn SubjectProducer>,
    pub(crate) batch_limit: usize,
    pub(crate) waiting: bool,
    pub(crate) now: i64,
}
