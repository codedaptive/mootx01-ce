// corpus_content_engine_drop.rs: `impl Drop for CorpusContentEngine`, the drain-worker
// safety net for a host that never calls `drop_ingest_queue`.

use super::*;

/// The safety net for a host that releases its last `Arc` without calling
/// `drop_ingest_queue`: it stops the drain worker but does not guarantee the
/// worker has exited. A release that lands mid-pass, on the worker itself,
/// cannot wait for it, so that pass finishes first and the worker releases the
/// queue when the pass ends. Only an explicit `drop_ingest_queue` guarantees
/// the exit; a host that needs the estate file closed calls it. Reachable
/// because the worker holds the engine weakly (see `mount_ingest_queue`);
/// idempotent with the explicit teardown.
impl Drop for CorpusContentEngine {
    fn drop(&mut self) {
        self.drop_ingest_queue();
    }
}
