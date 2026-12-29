// active_chunks.rs: `Corpus::active_chunks`, the live chunks a rebuild replays.

use super::*;

impl Corpus {
    /// Replay only live chunks: covered rows and recall-suppressed sources are
    /// excluded before training, embedding or budget accounting. Re-ingesting a
    /// soft-removed source reactivates its canonical, uncovered rows.
    pub(super) fn active_chunks(&self) -> CorpusKitResult<Vec<Chunk>> {
        let removed = self.removed_source_store.removed_ids()?;
        self.bundle_store.active_chunks_limited(usize::MAX, &removed)
    }
}
