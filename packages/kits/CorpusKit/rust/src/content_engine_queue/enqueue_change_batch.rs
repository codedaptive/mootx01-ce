// enqueue_change_batch.rs: `CorpusContentEngine::enqueue_change_batch`, enqueueing many content
// change references in one backend transaction.

use super::*;

impl CorpusContentEngine {
    /// Enqueue many change references in ONE backend transaction. Each tuple is
    /// the job and the write instant of its enqueue (see `enqueue_change`); the
    /// instant feeds only that job's queue stamp.
    pub fn enqueue_change_batch(
        self: &Arc<Self>,
        items: &[(ContentIndexJob, i64)],
    ) -> CorpusKitResult<()> {
        if items.is_empty() {
            return Ok(());
        }
        let mounted = self
            .queue_state()
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("content queue lock poisoned".into()))?
            .is_some();
        if !mounted {
            self.mount_ingest_queue()?;
        }
        let mut guard = self
            .queue_state()
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("content queue lock poisoned".into()))?;
        let state = match guard.as_mut() {
            Some(s) => s,
            None => return Ok(()),
        };
        let mut jobs = Vec::with_capacity(items.len());
        for (payload, write_instant_millis) in items {
            let submitted_at = self.estate_clocks.queue_stamp(*write_instant_millis)?;
            let bytes = serde_json::to_vec(payload).map_err(|e| {
                CorpusKitError::StoreUnavailable(format!("content job encode: {e}"))
            })?;
            jobs.push(Job {
                id: JobId(uuid::Uuid::new_v4().simple().to_string()),
                stream_id: content_encode_stream_id(),
                submitted_at,
                priority: 50,
                payload: bytes,
                extensions: serde_json::Map::new(),
            });
        }
        // The batch inserts in one transaction that can roll back. A count read
        // inside it is not trusted as a baseline or a low.
        let _write = state
            .terminal_completions
            .begin(&state.queue)
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("content enqueue batch: {e:?}")))?;
        state
            .queue
            .send_batch(&jobs)
            .map(|_| ())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("content enqueue batch: {e:?}")))
    }
}
