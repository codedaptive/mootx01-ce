// engine_reads.rs: `CorpusContentEngine` source and index reads: `source_records_for` through `all_index_states`, with the deferred vector index bracket and the GLK orchestration surface.

use super::*;

impl CorpusContentEngine {
    /// Batch-resolve current source records for the given IDs. Delegates to
    /// the source's `records_for` (one WHERE…IN query); exposes the source
    /// through a pub(crate) seam so the queue module does not need direct
    /// field access.
    pub(crate) fn source_records_for(
        &self,
        ids: &[&str],
    ) -> CorpusKitResult<HashMap<String, CorpusContentRecord>> {
        self.source.records_for(ids)
    }

    pub(crate) fn begin_deferred_vector_index(&self) -> CorpusKitResult<()> {
        self.vector_store
            .begin_deferred_index()
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))
    }

    pub(crate) fn publish_vector_index(&self) -> CorpusKitResult<()> {
        self.vector_store
            .publish_resident_index()
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))
    }

    // ── GLK orchestration surface ────────────────────────────────────────

    /// BM25-only top-k in the coordinator's tuple shape, keyed by canonical
    /// content ID. Propagates keyword and tombstone read errors.
    pub fn bm25_top_k_by_source(&self, query: &str, limit: usize) -> CorpusKitResult<Vec<(String, f32)>> {
        self.bm25_top_k(query, limit)
    }

    /// `bm25_top_k_by_source` restricted to the sources in `within`
    /// (scope-first lexical read).
    pub fn bm25_top_k_by_source_within(
        &self,
        query: &str,
        limit: usize,
        within: &std::collections::HashSet<String>,
    ) -> CorpusKitResult<Vec<(String, f32)>> {
        self.bm25_top_k_within(query, limit, Some(within))
    }

    /// Live indexed content IDs — the intake backfill's skip set.
    pub fn indexed_source_ids(&self) -> CorpusKitResult<std::collections::HashSet<String>> {
        Ok(self.indexed_content_ids()?.into_iter().collect())
    }

    /// The members of `candidates` that are live indexed content. Same
    /// membership as `indexed_source_ids` restricted to `candidates`, read by
    /// content ID (chunked indexed `IN` statements), so a caller that owns a
    /// small ID set pays for that set and not for the whole index.
    pub fn indexed_source_ids_among(
        &self,
        candidates: &std::collections::HashSet<String>,
    ) -> CorpusKitResult<std::collections::HashSet<String>> {
        self.index_state.active_indexed_content_ids(candidates)
    }

    /// Indexed content-row count (content-unit semantics).
    pub fn count(&self) -> CorpusKitResult<usize> {
        self.index_state.active_indexed_count()
    }

    /// The estate's single dense vector store (borrowed by GLK's recall
    /// vector lane — one store, one resident array).
    pub fn shared_vector_store(&self) -> Arc<VectorStore> {
        Arc::clone(&self.vector_store)
    }

    /// Clear one content ID's derived state directly (expunge/withdraw path).
    ///
    /// `now_millis` is the caller's clock, in Unix epoch milliseconds. It is
    /// stamped into the removed content's tombstone `updated_at`, written
    /// through `clear_derived_state` and `soft_remove`.
    ///
    /// The removal path reads no engine clock: the caller supplies the instant,
    /// so the same inputs write the same tombstone on every run.
    pub fn remove_content(&self, id: &str, now_millis: i64) -> CorpusKitResult<()> {
        Self::validate(id)?;
        self.clear_derived_state(id, now_millis)
    }

    /// Embed on the default signal (the recall probe surface).
    pub fn embed(&self, text: &str) -> CorpusKitResult<engram_lib::Engram> {
        let handle = self.slots[0].handle.lock().unwrap();
        handle
            .provider()
            .embed(text)
            .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{e:?}")))
    }

    /// Per-content derived-index coverage attestations (the engine's ONLY
    /// integrity surface — no second content Merkle hierarchy).
    pub fn index_coverage_attestations(&self) -> CorpusKitResult<Vec<(String, i64, String)>> {
        Ok(self
            .index_state_all_states()?
            .into_iter()
            .map(|s| (s.content_id, s.revision, s.digest))
            .collect())
    }

    fn index_state_all_states(
        &self,
    ) -> CorpusKitResult<Vec<crate::index_state_store::CorpusIndexState>> {
        Ok(self
            .index_state
            .all_states()?
            .into_iter()
            .filter(|s| s.content_id != FEED_CURSOR_ROW_ID)
            .collect())
    }

    /// All non-cursor index-state rows for this corpus engine.
    ///
    /// A state probe: no production code calls it. The tests of this kit and of
    /// GeniusLocusKit read it to see which content IDs are indexed and what each
    /// row records. The feed-cursor sentinel row is excluded.
    pub fn all_index_states(
        &self,
    ) -> CorpusKitResult<Vec<crate::index_state_store::CorpusIndexState>> {
        self.index_state_all_states()
    }
}
