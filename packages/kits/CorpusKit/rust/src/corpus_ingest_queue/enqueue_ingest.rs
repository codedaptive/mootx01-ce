// enqueue_ingest.rs: `Corpus::enqueue_ingest`, enqueueing one text for ingest.

use super::*;

impl Corpus {
    /// Enqueue text for asynchronous ingest onto the corpus's ingest queue.
    /// Mounts the queue on demand if absent (hence `&Arc<Self>`, matching the
    /// Swift lazy-mount). Empty text is skipped. `source_id` is the stable source
    /// handle (drawer id in the GLK context); `now_millis` is the capture instant
    /// in milliseconds since epoch (deterministic — no clock read in the engine).
    pub fn enqueue_ingest(
        self: &Arc<Self>,
        text: &str,
        source_id: &str,
        now_millis: i64,
    ) -> CorpusKitResult<()> {
        if text.is_empty() {
            return Ok(());
        }
        // Lazy mount (drops the borrow before re-locking inside mount).
        let mounted = self
            .ingest_queue
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into()))?
            .is_some();
        if !mounted {
            self.mount_ingest_queue()?;
        }

        let job = IngestJob::new(source_id.to_string(), text.to_string(), now_millis);
        let mut guard = self
            .ingest_queue
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into()))?;
        let state = match guard.as_mut() {
            Some(s) => s,
            None => return Ok(()),
        };
        // The storage-instance clock orders encode/import jobs across all openers.
        let submitted_at = self.estate_clocks().queue_stamp(now_millis)?;
        let queue_job = job
            .to_job(encode_stream_id(), submitted_at)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest job encode: {e}")))?;
        state
            .queue
            .send(&queue_job)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest enqueue: {e:?}")))
    }
}
