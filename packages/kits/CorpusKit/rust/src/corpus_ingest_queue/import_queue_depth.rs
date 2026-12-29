// import_queue_depth.rs: `Corpus::import_queue_depth`, the import drain's outstanding work.

use super::*;

impl Corpus {
    /// The bulk-IMPORT drain's outstanding work — the import-stream twin of
    /// `ingest_queue_depth`. `(pending, in_flight)` scoped to the `"import"`
    /// stream only (both counts are stream-scoped aggregates, so a concurrent live
    /// capture's encode job never inflates the import probe). Both zero means
    /// every enqueued import job has been chunk+BM25-ingested and replied.
    /// Read-only; safe to poll while the import worker runs.
    pub fn import_queue_depth(&self) -> CorpusKitResult<(usize, usize)> {
        let queue = {
            let guard = self.ingest_queue.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => Arc::clone(&s.queue),
                None => return Ok((0, 0)),
            }
        };
        let pending = queue
            .pending_count_for_stream(&import_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("import depth pending: {e:?}")))?;
        let in_flight = queue
            .in_flight_count_for_stream(&import_stream_id())
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("import depth in_flight: {e:?}")))?;
        Ok((pending, in_flight))
    }
}
