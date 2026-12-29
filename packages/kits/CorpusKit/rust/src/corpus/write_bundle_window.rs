// write_bundle_window.rs: `Corpus::write_bundle_window`, writes one chunked window in one transaction.

use super::*;

impl Corpus {
    /// Write one chunked window in ONE transaction block: reactivate each non-empty
    /// item's source, insert its chunks idempotently, scrub rows covered by the transaction's
    /// current frontier, and index eligible canonical changes in the durable InvertedIndexStore.
    /// Every write uses the block's own handle (PERSISTENCEKIT_SPEC B-2a). Eligible changes
    /// in a committed window remain keyword-searchable even when a later window is refused
    /// (the Swift twin is `writeChunkWindow`). Returns two item-aligned sets: new uncovered
    /// inserts for maintained counts, and uncovered canonical changes for derived state.
    /// Covered physical inserts remain stored, scrubbed, but belong to neither result set.
    /// A soft reactivation uses stored records rather than submitted duplicates.
    /// Sharded import defers keyword writes until its canonical-only shard merge.
    pub(super) fn write_bundle_window(
        &self, window: &[(&str, i64, Vec<Chunk>)], index_keywords: bool,
    ) -> CorpusKitResult<(Vec<Vec<Chunk>>, Vec<Vec<Chunk>>)> {
        let mut inserted = Vec::new();
        let mut derived = Vec::new();
        let mut changes = Vec::new();
        self.inverted_index.begin_writes();
        let written = with_transaction(self.storage.as_ref(), IsolationLevel::Serializable, |txn| {
            changes.clear();
            let rows = txn.row_store();
            inserted.clear();
            derived.clear();
            for (source_id, now_millis, chunks) in window {
                let (new, canonical) = self.insert_canonical_item(source_id, *now_millis, chunks, &rows)?;
                if index_keywords {
                    for chunk in &canonical {
                        changes.push(self.inverted_index.index_into(
                            &chunk.id.to_string(), &default_keyword_tokens(&chunk.text), rows.as_ref(),
                        ).map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?);
                    }
                }
                inserted.push(new);
                derived.push(canonical);
            }
            Ok(())
        }, |e| CorpusKitError::StoreUnavailable(e.to_string()));
        written.inspect_err(|_| self.inverted_index.abandon_writes())?;
        self.inverted_index.commit_writes(&changes);
        Ok((inserted, derived))
    }

    fn insert_canonical_item(
        &self, source_id: &str, now: i64, chunks: &[Chunk], rows: &Arc<dyn persistence_kit::RowStore>,
    ) -> CorpusKitResult<(Vec<Chunk>, Vec<Chunk>)> {
        if chunks.is_empty() { return Ok((Vec::new(), Vec::new())); }
        let predicate = persistence_kit::StoragePredicate::Eq(
            persistence_kit::Column::new("removed_sources", "source_id"), persistence_kit::TypedValue::Text(source_id.into()));
        let reactivating = rows.count("removed_sources", Some(&predicate))
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))? > 0;
        self.removed_source_store.clear_removed_into(source_id, rows.as_ref())?;
        let mut inserted = self.bundle_store.insert_into(chunks, now, rows)?;
        // The frontier may advance after allocation. Keep the allocated id and stamp, but scrub
        // covered rows and exclude them from count/derived inputs before indexing this window.
        if let Some(frontier) = crate::erasure_store::stamp_in(rows.as_ref(), source_id)? {
            crate::bundle_store::scrub_source_in(rows.as_ref(), source_id, frontier)?;
            inserted.retain(|chunk| chunk.hlc > frontier);
        }
        let canonical = if reactivating {
            BundleStore::canonical_chunks_in(rows.as_ref(), chunks)?
        } else { inserted.clone() };
        Ok((inserted, canonical))
    }
}
