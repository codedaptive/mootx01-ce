use super::*;

impl Corpus {
    pub(crate) fn await_ingest_drain_within(&self, timeout: Duration) -> CorpusKitResult<()> {
        let queue = {
            let guard = self.ingest_queue.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => Arc::clone(&s.queue),
                None => return Ok(()),
            }
        };
        queue
            .await_drain_for_stream(&encode_stream_id(), Duration::from_millis(20), timeout)
            .map_err(|e| {
                crate::content_engine_queue::drain_await_error(e, "await_ingest_drain latch")
            })?;
        self.publish_vector_index()
    }
}
