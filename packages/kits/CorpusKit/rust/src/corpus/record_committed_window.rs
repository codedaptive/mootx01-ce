// record_committed_window.rs: `Corpus::record_committed_window`, records a committed window and folds it into the maintained counts.

use super::*;

impl Corpus {
    /// Fold a committed window into this corpus's in-memory state: the chunk-to-source
    /// map for eligible canonical changes, and maintained counts for new eligible inserts.
    /// Covered physical inserts belong to neither input set. Runs only after the window's
    /// block commits, so a window that rolled back leaves both untouched.
    pub(super) fn record_committed_window(
        &self, canonical: &[Vec<Chunk>], inserted: &[Vec<Chunk>],
    ) -> CorpusKitResult<()> {
        {
            let mut csm = self.chunk_source_map.lock()
                .map_err(|_| CorpusKitError::StoreUnavailable("chunk-source map lock poisoned".into()))?;
            for chunk in canonical.iter().flatten() {
                csm.insert(chunk.id, chunk.source_id.clone());
            }
        }
        for inserted_chunks in inserted {
            self.fold_chunks_into_counts(inserted_chunks)?;
        }
        Ok(())
    }

    /// Fold the written chunks into every trainable slot's maintained-counts
    /// accumulator — the per-chunk "increment as we go" write path
    /// (`add_to_counts`). Cheap (O(chunk·vocab)); non-trainable slots are skipped.
    /// Does NOT persist: persistence batches at the caller's boundary
    /// (`persist_maintained_counts`), because re-serializing the whole counts blob
    /// per chunk would be O(N·vocab) over an import.
    fn fold_chunks_into_counts(&self, chunks: &[Chunk]) -> CorpusKitResult<()> {
        if chunks.is_empty() {
            return Ok(());
        }
        for slot in &self.slots {
            let mut guard = slot.counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("counts accumulator lock poisoned".into())
            })?;
            if let Some(state) = guard.as_mut() {
                for chunk in chunks {
                    state.accumulator.add_to_counts(&chunk.text);
                }
                state.document_count += chunks.len();
            }
        }
        Ok(())
    }
}
