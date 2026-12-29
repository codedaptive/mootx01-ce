// feed_cursor.rs: `CorpusContentEngine` the feed cursor, `indexed_content_ids`, the training constants and the training and backfill fault seams.

use super::*;

impl CorpusContentEngine {
    pub(super) fn advance_feed_cursor(&self, cursor: &str, now_millis: i64) -> CorpusKitResult<()> {
        // Feed-cursor sentinel carries a zero bitmap: no lifecycle bits, no coverage,
        // no generation.
        self.index_state.advance(&CorpusIndexState {
            content_id: FEED_CURSOR_ROW_ID.to_string(),
            revision: 0,
            digest: String::new(),
            index_version: CONTENT_ENGINE_INDEX_VERSION,
            applied_cursor: Some(cursor.to_string()),
            updated_at_millis: now_millis,
            operational_bitmap: 0,
        })
    }

    /// The last applied feed cursor.
    pub fn applied_feed_cursor(&self) -> CorpusKitResult<Option<String>> {
        Ok(self
            .index_state
            .state(FEED_CURSOR_ROW_ID)?
            .and_then(|s| s.applied_cursor))
    }

    /// Content IDs with a live, non-removed checkpoint. The feed-cursor
    /// sentinel and soft-removed tombstones are excluded — callers see only
    /// the active indexed content set.
    pub fn indexed_content_ids(&self) -> CorpusKitResult<Vec<CorpusContentId>> {
        Ok(self
            .index_state
            .active_indexed_states()?
            .into_iter()
            .map(|s| s.content_id)
            .collect())
    }

    // ── Training ─────────────────────────────────────────────────────────

    /// Minimum content-count threshold for a "stable" auto-trained basis.
    ///
    /// Below this count a 2× corpus growth triggers a growth retrain; above
    /// it only an explicit `reindex` retrains (the "stable" contract).
    pub const PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD: usize = 50;

    /// Training page size — bounds transient text memory to one page; the
    /// accumulator state is vocabulary-scale regardless, and the trained
    /// basis is byte-identical for every page size.
    pub const TRAINING_PAGE_SIZE: usize = 2_000;

    /// Test seam: throw AFTER the named provider's training commit, which in a
    /// reindex pass holds no basis row (those commit at the publish).
    pub fn arm_train_fault_after(&self, model_id: Option<&str>) {
        *self.train_fault_after_model.lock().unwrap() = model_id.map(str::to_string);
    }
    /// Test seam: throw BEFORE the named provider's commit.
    pub fn arm_train_fault_before_commit(&self, model_id: Option<&str>) {
        *self.train_fault_before_commit_model.lock().unwrap() = model_id.map(str::to_string);
    }
    /// Test seam: backfill fault hook.
    pub fn arm_backfill_fault_hook(&self, hook: Option<ContentBackfillFaultHook>) {
        *self.backfill_fault_hook.lock().unwrap() = hook;
    }
}
