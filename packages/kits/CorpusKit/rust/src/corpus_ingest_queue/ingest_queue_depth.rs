// ingest_queue_depth.rs: `Corpus::ingest_queue_depth`, the encode drain's outstanding work.

use super::*;

impl Corpus {
    /// The corpus ingest drain's outstanding work, as a point-in-time snapshot
    /// for status reporting. Returns `(pending, in_flight)`: `pending` is jobs
    /// submitted but not yet claimed (the `new/` frontier), `in_flight` is jobs
    /// claimed and mid-encode (the `cur/` frontier). Their sum is the encode
    /// work the drain has left; both zero means the drain is idle — everything
    /// enqueued has been encoded and replied.
    ///
    /// Read-only: this OBSERVES the queue frontiers, it never claims or drains,
    /// so it is safe to poll from any thread while the drain worker runs.
    /// Returns `(0, 0)` when no queue is mounted — an unmounted queue has had
    /// nothing enqueued this session, so it has no outstanding work.
    pub fn ingest_queue_depth(&self) -> CorpusKitResult<(usize, usize)> {
        let queue = {
            let guard = self.ingest_queue.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => Arc::clone(&s.queue),
                None => return Ok((0, 0)),
            }
        };
        // Stream-scoped pending count — counts only encode jobs, not the other
        // streams on the shared queue.sqlite.
        let pending = queue
            .pending_count_for_stream(&encode_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest depth pending: {e:?}")))?;
        // Stream-scoped in-flight: the shared queue.sqlite carries other live streams ("import"), and an
        // unscoped count would report the encode drain as busy while only import jobs are mid-ingest.
        // Unscoped counts are not used in a multi-stream estate.
        let in_flight = queue
            .in_flight_count_for_stream(&encode_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("ingest depth in_flight: {e:?}")))?;
        Ok((pending, in_flight))
    }
}
