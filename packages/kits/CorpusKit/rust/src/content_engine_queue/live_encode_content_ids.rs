// live_encode_content_ids.rs: `CorpusContentEngine::live_encode_content_ids`, the
// content IDs already owed by a pending or claimed upsert job.

use super::*;

impl CorpusContentEngine {
    /// The content IDs that already have a pending or claimed UPSERT job on the
    /// encode stream. A producer subtracts this set from what it is about to
    /// enqueue so a drawer is never queued twice while its first job is still
    /// owed. Non-claiming. The queue keeps the item identity inside the job
    /// payload (no key column), so this decodes the live frontier once: cost is
    /// the size of the pending plus claimed jobs, which is why it is read once
    /// per sweep and not once per enqueue. Mounts the queue on demand.
    /// Empty when the backend keeps no shared frontier.
    pub fn live_encode_content_ids(
        self: &Arc<Self>,
    ) -> CorpusKitResult<std::collections::HashSet<String>> {
        let mounted = self
            .queue_state()
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("content queue lock poisoned".into()))?
            .is_some();
        if !mounted {
            self.mount_ingest_queue()?;
        }
        let queue = {
            let guard = self.queue_state().lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("content queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => Arc::clone(&s.queue),
                None => return Ok(Default::default()),
            }
        };
        let jobs = queue
            .live_jobs(&content_encode_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("content live jobs: {e:?}")))?;
        Ok(jobs
            .iter()
            .filter_map(|job| serde_json::from_slice::<ContentIndexJob>(&job.payload).ok())
            .filter(|payload| payload.kind == ContentIndexJobKind::Upsert)
            .map(|payload| payload.content_id)
            .collect())
    }
}
