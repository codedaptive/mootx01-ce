// enqueue_ingest_batch_import.rs: `Corpus::enqueue_ingest_batch_import`, enqueueing bulk-import jobs.

use super::*;

impl Corpus {
    /// Enqueue many BULK-IMPORT jobs in one pass — the import twin of
    /// `enqueue_ingest_batch`. Identical durable job rows on the SAME
    /// queue.sqlite, tagged with the `"import"` stream so ONLY the discrete
    /// import drain worker claims them (chunk + BM25, no embed/train — the
    /// import cycle retrains + embeds once at the end). Cold-start safe: a crash
    /// mid-import leaves durable rows that the import worker reclaims and
    /// resumes on remount.
    pub fn enqueue_ingest_batch_import(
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
                .to_job(import_stream_id(), submitted_at)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("import job encode: {e}")))?;
            jobs.push(queue_job);
        }
        state
            .queue
            .send_batch(&jobs)
            .map(|_| ())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("import enqueue batch: {e:?}")))
    }
}
