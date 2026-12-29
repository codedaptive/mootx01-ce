use locus_kit::estate::Estate;
use queuekit::QueueCheckpointStore;

pub(crate) struct ChestRebinWork {
    pub(crate) owed: Vec<String>,
    pub(crate) limit: usize,
    pub(crate) estate: Estate,
    pub(crate) checkpoints: QueueCheckpointStore,
    pub(crate) now: i64,
}
