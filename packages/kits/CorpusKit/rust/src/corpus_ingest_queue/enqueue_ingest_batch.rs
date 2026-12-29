// enqueue_ingest_batch.rs: `Corpus::enqueue_ingest_batch`, enqueueing many ingest jobs in one write.

use super::*;

impl Corpus {
    /// Enqueue many ingest jobs in one pass, the bulk twin of `enqueue_ingest`, for the post-import
    /// reindex. Builds every job under ONE ingest-queue lock, stamping each on the storage-instance queue HLC
    /// in sequence (deterministic), then hands the whole batch to `send_batch` in one write.
    /// Empty-text items are skipped. The caller chunks the input so the brief lock and the single
    /// write stay bounded against concurrent live captures.
    pub fn enqueue_ingest_batch(
        self: &Arc<Self>,
        items: &[(String, String, i64)],
    ) -> CorpusKitResult<()> {
        if items.is_empty() {
            return Ok(());
        }
        let mounted = self
            .ingest_queue
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into()))?
            .is_some();
        if !mounted {
            self.mount_ingest_queue()?;
        }

        let mut guard = self
            .ingest_queue
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into()))?;
        let state = match guard.as_mut() {
            Some(s) => s,
            None => return Ok(()),
        };
        let mut jobs = Vec::with_capacity(items.len());
        for (text, source_id, now_millis) in items {
            if text.is_empty() {
                continue;
            }
            let submitted_at = self.estate_clocks().queue_stamp(*now_millis)?;
            let job = IngestJob::new(source_id.clone(), text.clone(), *now_millis);
            let queue_job = job
                .to_job(encode_stream_id(), submitted_at)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest job encode: {e}")))?;
            jobs.push(queue_job);
        }
        state
            .queue
            .send_batch(&jobs)
            .map(|_| ())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest enqueue batch: {e:?}")))
    }
}
