// ingest_queue_depth.rs: `CorpusContentEngine::ingest_queue_depth`, the encode
// drain's outstanding work.

use super::*;

impl CorpusContentEngine {
    /// The encode drain's outstanding work: (pending, in_flight),
    /// stream-scoped.
    pub fn ingest_queue_depth(&self) -> CorpusKitResult<(usize, usize)> {
        let queue = {
            let guard = self.queue_state().lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("content queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => Arc::clone(&s.queue),
                None => return Ok((0, 0)),
            }
        };
        let pending = queue
            .pending_count_for_stream(&content_encode_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("content depth: {e:?}")))?;
        let in_flight = queue
            .in_flight_count_for_stream(&content_encode_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("content in_flight: {e:?}")))?;
        Ok((pending, in_flight))
    }
}
