// bm25_top_k_by_source.rs: `Corpus::bm25_top_k_by_source`, BM25 top-k aggregated to source level.

use super::*;

impl Corpus {
    /// BM25 keyword top-k by source (drawer) ID.
    ///
    /// Runs the BM25 index over `query`, aggregates chunk-level scores to
    /// source (drawer) level by taking the maximum chunk score per source,
    /// and returns up to `limit` `(source_id, score)` pairs sorted descending
    /// by score (source_id ascending on tie, for determinism).
    ///
    /// The `source_id` is the value passed as `source_id` to `Corpus::ingest`.
    /// For the GLK hybrid-recall path the caller ingests with
    /// `source_id = drawer_id`, so the returned IDs are drawer IDs directly.
    ///
    /// The chunk→source lookup reads canonical erasure admission and intersects it
    /// with the live in-memory `chunk_source_map` before keyword ranking.
    ///
    /// Empty queries and zero limits return no hits. Canonical admission and keyword
    /// load failures return a structured error rather than an empty or covered ranking.
    pub fn bm25_top_k_by_source(&self, query: &str, limit: usize) -> CorpusKitResult<Vec<(String, f32)>> {
        if limit == 0 || query.is_empty() { return Ok(Vec::new()); }
        let tokens = default_keyword_tokens(query);
        if tokens.is_empty() { return Ok(Vec::new()); }
        let allowed = self.ranking_sources()?;
        // Score every admissible chunk before aggregating by source. An arbitrary
        // number of chunks from one source cannot consume another source's slot.
        let sparse_hits = self.inverted_index.top_k_within(&tokens, usize::MAX, Default::default(),
            &|id| uuid::Uuid::parse_str(id).is_ok_and(|id| allowed.contains_key(&id)))
            .map_err(|e| CorpusKitError::StoreUnavailable(e.to_string()))?;
        let mut source_scores = std::collections::HashMap::new();
        for hit in sparse_hits {
            if let Some(source) = uuid::Uuid::parse_str(&hit.item_id).ok().and_then(|id| allowed.get(&id)) {
                let score = source_scores.entry(source.clone()).or_insert(0.0_f32);
                *score = score.max(hit.impact);
            }
        }
        let mut ranked: Vec<(String, f32)> = source_scores.into_iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(limit);
        Ok(ranked)
    }
}
