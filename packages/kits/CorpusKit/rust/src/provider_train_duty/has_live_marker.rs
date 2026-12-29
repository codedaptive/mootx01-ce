use super::{CorpusProviderTrainDuty, STREAM};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;

impl CorpusProviderTrainDuty {
    /// Whether any marker, whatever its generation, is pending or claimed. Claims nothing.
    pub(crate) fn has_live_marker(&self) -> CorpusKitResult<bool> {
        // CORPUSKIT_SPEC I-21: the owed read runs only over the PersistenceKit backend, where an
        // empty live_jobs means nothing owed (on any other backend it means "cannot list").
        // The duty's queue is typed QueueKit<PersistenceKitBackend>, so no other backend reaches it.
        self.queue.live_jobs(&STREAM)
            .map(|jobs| !jobs.is_empty())
            .map_err(|e| store_unavailable("provider train live jobs", e))
    }
}
