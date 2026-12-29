//! `impl Drop for EstateCoordinator`: The host may release the coordinator without calling `close`.

use super::*;

/// The host may release the coordinator without calling `close`. Dropping it
/// stops and joins each registered corpus engine's drain worker on the
/// dropping thread, so the coordinator's release, not a worker mid-pass, ends
/// the queue. `drop_ingest_queue` is idempotent, and `close` removes its
/// estate from `corpus_kits`, so estates already closed are not touched.
impl Drop for EstateCoordinator {
    fn drop(&mut self) {
        for corpus in self.corpus_kits.values() {
            corpus.drop_ingest_queue();
        }
    }
}
