// bm25_queries.rs: `CorpusContentEngine` the BM25 queries and their test seams, `score_sub_spans` and `model_id`.

use super::*;

impl CorpusContentEngine {
    #[cfg(feature = "test-seams")]
    pub fn test_bm25_query_invocation_count(&self) -> usize {
        self.bm25_query_invocation_count.load(Ordering::Relaxed)
    }

    #[cfg(feature = "test-seams")]
    pub fn test_reset_bm25_query_invocation_count(&self) {
        self.bm25_query_invocation_count.store(0, Ordering::Relaxed);
    }

    /// BM25-only top-k at content granularity — content IDs DIRECTLY.
    pub fn bm25_top_k(&self, query: &str, limit: usize) -> CorpusKitResult<Vec<(String, f32)>> {
        self.bm25_top_k_within(query, limit, None)
    }

    /// BM25 top-k restricted to `within` when given: the index ranks only the
    /// items of those content IDs (scope-first), so a scope's own best items
    /// are returned rather than whatever survives an estate-wide cut. `None`
    /// is the unscoped read.
    pub fn bm25_top_k_within(
        &self,
        query: &str,
        limit: usize,
        within: Option<&std::collections::HashSet<String>>,
    ) -> CorpusKitResult<Vec<(String, f32)>> {
        #[cfg(feature = "test-seams")]
        self.bm25_query_invocation_count.fetch_add(1, Ordering::Relaxed);
        if limit == 0 || query.is_empty() {
            return Ok(Vec::new());
        }
        let tokens = default_keyword_tokens(query);
        if tokens.is_empty() {
            return Ok(Vec::new());
        }
        // The candidate window starts at four times `limit`, saturating at usize::MAX.
        // Tombstoned content is dropped after per-content aggregation (ruling
        // R-71, point 2). A full pass with fewer than `limit` live ids doubles
        // the count; an unrepresentable doubling returns StoreUnavailable.
        let mut candidate_k = candidate_window::initial(limit, 0);
        let mut ranked: Vec<(String, f32)> = loop {
            let hits = match within {
                Some(scope) => self.inverted_index.top_k_within(
                    &tokens,
                    candidate_k,
                    Default::default(),
                    &|item: &str| scope.contains(content_id_from_item_key(item)),
                ),
                None => self.inverted_index.top_k(
                    &tokens,
                    candidate_k,
                    Default::default(),
                    crate::engine::Algorithm::BlockMaxWand,
                ),
            }.map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            let full = hits.len() >= candidate_k;
            let mut best: BTreeMap<String, f32> = BTreeMap::new();
            for hit in &hits {
                let id = content_id_from_item_key(&hit.item_id).to_string();
                let entry = best.entry(id).or_insert(0.0);
                if hit.impact > *entry {
                    *entry = hit.impact;
                }
            }
            let ids: HashSet<String> = best.keys().cloned().collect();
            let removed = self.removed_among(&ids)?;
            best.retain(|id, _| !removed.contains(id));
            if best.len() < limit && full {
                candidate_k = candidate_window::doubled(candidate_k).ok_or_else(|| {
                    CorpusKitError::StoreUnavailable(candidate_window::OVERFLOW_MESSAGE.into())
                })?;
                continue;
            }
            break best.into_iter().collect();
        };
        ranked.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        ranked.truncate(limit);
        Ok(ranked)
    }

    /// Compute sub-span max-cosine scores for a candidate set under a budget.
    ///
    /// Delegates entirely to `sub_span_scoring::score`, wiring `self.source`
    /// and `self.slots[0]`'s provider. See `sub_span_scoring` module doc for
    /// the full algorithm description, the budget and the cross-port contract.
    ///
    /// `candidate_ids` is a priority order: the budget serves the front of
    /// the slice first. Candidates absent from the source, candidates where
    /// the default provider returns Err on `embed_float`, and candidates
    /// whose text has no alphanumeric tokens are not included in the returned
    /// scores; candidates the aggregate window budget did not reach are
    /// listed in `unscored_ids`.
    pub fn score_sub_spans(
        &self,
        query: &str,
        candidate_ids: &[&str],
        budget: crate::sub_span_scoring::SubSpanBudget,
    ) -> crate::sub_span_scoring::SubSpanScoringOutcome {
        let handle = self.slots[0].handle.lock().unwrap();
        let provider = handle.provider();
        crate::sub_span_scoring::score(
            query,
            candidate_ids,
            self.source.as_ref(),
            provider,
            crate::sub_span_scoring::DEFAULT_WINDOW_TOKENS,
            crate::sub_span_scoring::DEFAULT_OVERLAP_TOKENS,
            budget,
        )
    }

    /// The default signal's model ID.
    pub fn model_id(&self) -> String {
        self.slots[0].model_id.clone()
    }
}
