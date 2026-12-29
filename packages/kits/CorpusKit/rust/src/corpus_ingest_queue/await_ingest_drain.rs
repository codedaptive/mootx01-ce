// await_ingest_drain.rs: `Corpus::await_ingest_drain`, the synchronous encode drain barrier.

use super::*;

impl Corpus {
    /// Block until the corpus's ingest queue has fully drained — every enqueued
    /// encode job processed and replied. A batch's installed `on_encoded` callback
    /// runs in the process draining it, with the pass's encode-end instant, before
    /// terminal replies. Returns immediately
    /// when no queue is mounted.
    pub fn await_ingest_drain(&self) -> CorpusKitResult<()> {
        self.await_ingest_drain_within(Duration::from_secs(30))
    }
}
