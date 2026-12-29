// refused_ingest.rs: the `Corpus` record of queued writes the drain refused permanently: recording,
// clearing and reading it.

use super::*;

impl Corpus {
    /// Record a permanent refusal for the caller to read through `ingest_refused_content`.
    pub(super) fn record_refused_ingest(&self, source_id: &str, error: CorpusKitError) {
        if let Ok(mut refused) = self.refused_ingest.lock() {
            refused.insert(source_id.to_string(), error);
        }
    }

    /// Reply an import job `Blocked` at once and record why: a permanent refusal is not retried.
    pub(super) fn refuse_and_block(&self, queue: &IngestQueue, job: &Job, source_id: &str, error: CorpusKitError) {
        self.record_refused_ingest(source_id, error);
        let _ = queue.reply(&job.id, ObservationStatus::Blocked, vec![]);
    }

    /// Drop the refusal recorded for `source_id` at a successful ingest boundary, queued or direct.
    pub(crate) fn clear_refused_ingest(&self, source_id: &str) {
        if let Ok(mut refused) = self.refused_ingest.lock() {
            refused.remove(source_id);
        }
    }

    /// The queued writes the drain refused permanently, by source id, each with the structured
    /// refusal (today only `CounterExhausted`). Each such job was replied `Blocked` once and is
    /// not retried. An entry is removed when a later ingest of its source succeeds.
    pub fn ingest_refused_content(&self) -> CorpusKitResult<BTreeMap<String, CorpusKitError>> {
        self.refused_ingest
            .lock()
            .map(|refused| refused.clone())
            .map_err(|_| CorpusKitError::StoreUnavailable("refused ingest lock poisoned".into()))
    }
}
