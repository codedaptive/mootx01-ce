// count.rs: `Corpus::count`, the number of active chunks.

use super::*;

impl Corpus {
    /// Count the chunks in the bundle store across all ACTIVE sources.
    ///
    /// A removed source's chunks remain stored; they are excluded here so the
    /// count reflects live recall content. Fast path (a plain row count) when
    /// nothing is removed.
    pub fn count(&self) -> CorpusKitResult<usize> {
        let removed = self.removed_source_store.removed_ids()?;
        if removed.is_empty() {
            return self.bundle_store.count(None);
        }
        let all = self.bundle_store.all_chunks(None)?;
        Ok(all.iter().filter(|c| !removed.contains(&c.source_id)).count())
    }
}
