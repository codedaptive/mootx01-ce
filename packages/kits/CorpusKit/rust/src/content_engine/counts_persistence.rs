// counts_persistence.rs: `CorpusContentEngine` `persist_counts_snapshot`, `persist_counts`, the maintained counts reads and `removed_among`.

use super::*;

impl CorpusContentEngine {
    /// Persist every slot's in-memory counts accumulator as its counts row,
    /// under the counts commit lock. Never clears the invalidation sentinel
    /// (`clears_invalidation = false`). No production path calls it in either
    /// the engine or the drain worker; only a test drives this method.
    pub fn persist_counts_snapshot(&self, now_millis: i64) -> CorpusKitResult<()> {
        let _commit_guard = self
            .counts_commit_lock
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("counts commit lock poisoned".into()))?;
        self.persist_counts(now_millis)
    }

    fn persist_counts(&self, now_millis: i64) -> CorpusKitResult<()> {
        for slot in &self.slots {
            let (model_id, model_version) = {
                let handle = slot.handle.lock().unwrap();
                let p = handle.provider();
                (p.model_id().to_string(), p.model_version().to_string())
            };
            let counts = slot.counts.lock().unwrap();
            let Some(state) = counts.as_ref() else {
                continue;
            };
            // The persisted counts are the immutable publication snapshot;
            // reference contributions remain authoritative until provider
            // publication. Routed through persist_counts_into so this path
            // uses the same layout decision as the training commit.
            self.counts_store.persist_counts_into(
                state.accumulator.as_ref(),
                &model_id,
                &model_version,
                state.document_count,
                state.vocab_anchor,
                now_millis,
                &self.storage.row_store(),
                // Incremental maintenance persist: never clears the sentinel.
                false,
            )?;
        }
        Ok(())
    }

    /// The vocab-growth anchor (content-unit semantics).
    pub fn maintained_vocab_anchor(&self) -> usize {
        self.slots
            .iter()
            .filter_map(|slot| slot.counts.lock().unwrap().as_ref().map(|s| s.vocab_anchor))
            .max()
            .unwrap_or(0)
    }

    /// Canonical records represented by the base snapshot plus durable deltas.
    pub fn maintained_document_count(&self) -> usize {
        self.slots
            .iter()
            .filter_map(|slot| {
                slot.counts
                    .lock()
                    .unwrap()
                    .as_ref()
                    .map(|state| state.document_count)
            })
            .max()
            .unwrap_or(0)
    }

    // ── Recall ───────────────────────────────────────────────────────────

    /// The members of `ids` that the checkpoint store marks removed
    /// (tombstones). One batched read per call; an empty set reads nothing.
    pub(super) fn removed_among(&self, ids: &HashSet<String>) -> CorpusKitResult<HashSet<String>> {
        self.index_state.removed_content_ids(ids)
    }
}
