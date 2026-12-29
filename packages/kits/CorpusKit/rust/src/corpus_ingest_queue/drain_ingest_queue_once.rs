// drain_ingest_queue_once.rs: `Corpus::drain_ingest_queue_once`, one explicit encode drain pass.

use super::*;

impl Corpus {
    /// Drain one limited batch of available encode jobs, invoke the installed
    /// `on_encoded` callback for decodable IDs with the encode-end instant read
    /// once from the drain clock, then attempt terminal replies.
    /// Returns the number of jobs in the pass. Reachable for tests to drive the
    /// drain deterministically.
    pub fn drain_ingest_queue_once(&self) -> CorpusKitResult<usize> {
        let queue = {
            let guard = self.ingest_queue.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("ingest queue lock poisoned".into())
            })?;
            match guard.as_ref() {
                Some(s) => Arc::clone(&s.queue),
                None => return Ok(0),
            }
        };
        self.drain_with_queue(&queue)
    }
}
