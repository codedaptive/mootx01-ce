// remove.rs: `Corpus::remove`, removes a source from recall.

use super::*;

impl Corpus {
    /// Remove a source document from the recall index.
    ///
    /// Removes the source's chunks from BM25 and deletes their vectors
    /// from VectorStore. Content rows are preserved in the chunks table;
    /// the source will no longer appear in recall results. To erase
    /// verbatim chunk content, use `expunge(source_id, now_millis)` instead.
    pub fn remove(&self, source_id: &str) -> CorpusKitResult<()> {
        // `removed_at` is audit-only metadata read from the wall clock (`remove` takes no
        // instant); not a deterministic computation input. Epoch
        // MILLISECONDS: it lands in a `TypedValue::Timestamp`, a millisecond codec.
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        self.remove_at(source_id, now_ms)
    }
}
