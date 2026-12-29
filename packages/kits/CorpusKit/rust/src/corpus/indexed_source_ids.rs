// indexed_source_ids.rs: `Corpus::indexed_source_ids`, the indexed source ids.

use super::*;

impl Corpus {
    /// Return the set of drawer IDs that have at least one chunk in the store —
    /// i.e. every source_id that has been ingested. Used by `reindex_missing`
    /// to identify already-indexed drawers and skip them in the backfill.
    pub fn indexed_source_ids(&self) -> CorpusKitResult<std::collections::HashSet<String>> {
        self.bundle_store.all_source_ids(None)
    }
}
