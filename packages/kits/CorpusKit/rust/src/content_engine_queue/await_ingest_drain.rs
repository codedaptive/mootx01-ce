// await_ingest_drain.rs: `CorpusContentEngine::await_ingest_drain`, the drain barrier with the
// 30-second window, through `await_ingest_drain_within` (await_ingest_drain_within.rs).

use super::*;

impl CorpusContentEngine {
    /// Block until the encode stream fully drains and its terminal writes commit,
    /// then publish the resident vector index. Uses a 30-second no-progress window.
    pub fn await_ingest_drain(&self) -> CorpusKitResult<()> {
        self.await_ingest_drain_within(Duration::from_secs(30))
    }
}
