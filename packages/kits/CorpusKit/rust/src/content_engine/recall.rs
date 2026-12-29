// recall.rs: `CorpusContentEngine` `recall`.

use super::*;

impl CorpusContentEngine {
    /// Hybrid recall aggregated to canonical content IDs. Tombstoned content is
    /// dropped from each lane after aggregation and before the rank fusion
    /// (ruling R-71, point 2).
    pub fn recall(&self, query: &str, limit: usize) -> CorpusKitResult<Vec<CorpusContentHit>> {
        if limit == 0 || query.is_empty() {
            return Ok(Vec::new());
        }
        let (probe, model_id) = {
            let handle = self.slots[0].handle.lock().unwrap();
            let provider = handle.provider();
            (
                provider
                    .embed(query)
                    .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{e:?}")))?,
                provider.model_id().to_string(),
            )
        };
        let tokens = default_keyword_tokens(query);
        // Each lane starts at four times `limit`, saturating at usize::MAX,
        // with a floor of 32. After tombstoned ids are dropped, a full pass
        // with fewer than `limit` live ids doubles the count for both lanes;
        // an unrepresentable doubling returns StoreUnavailable. The probe
        // above is embedded once and reused by every pass.
        let mut candidate_k = candidate_window::initial(limit, 32);
        let (vector_best, keyword_best) = loop {
            let vector_matches = self
                .vector_store
                .find_nearest(&probe, &model_id, candidate_k)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            let keyword_hits = self.inverted_index.top_k(
                &tokens,
                candidate_k,
                Default::default(),
                crate::engine::Algorithm::BlockMaxWand,
            ).map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
            let vector_full = vector_matches.len() >= candidate_k;
            let keyword_full = keyword_hits.len() >= candidate_k;

            let mut vector_best: BTreeMap<String, (f32, String)> = BTreeMap::new();
            for m in &vector_matches {
                let id = content_id_from_item_key(&m.item_id).to_string();
                let score = (256 - m.distance) as f32;
                match vector_best.get(&id) {
                    Some((existing, _)) if *existing >= score => {}
                    _ => {
                        vector_best.insert(id, (score, m.item_id.clone()));
                    }
                }
            }
            let mut keyword_best: BTreeMap<String, (f32, String)> = BTreeMap::new();
            for hit in &keyword_hits {
                let id = content_id_from_item_key(&hit.item_id).to_string();
                match keyword_best.get(&id) {
                    Some((existing, _)) if *existing >= hit.impact => {}
                    _ => {
                        keyword_best.insert(id, (hit.impact, hit.item_id.clone()));
                    }
                }
            }

            // One batched tombstone read over the union of both lanes' ids (the
            // Swift recall reads the same union once); the removed set then drops
            // from each lane.
            let lane_ids: HashSet<String> = vector_best
                .keys()
                .chain(keyword_best.keys())
                .cloned()
                .collect();
            let removed = self.removed_among(&lane_ids)?;
            vector_best.retain(|id, _| !removed.contains(id));
            keyword_best.retain(|id, _| !removed.contains(id));

            let live_count = vector_best
                .keys()
                .chain(keyword_best.keys())
                .collect::<HashSet<_>>()
                .len();
            if live_count >= limit || (!vector_full && !keyword_full) {
                break (vector_best, keyword_best);
            }
            candidate_k = candidate_window::doubled(candidate_k).ok_or_else(|| {
                CorpusKitError::StoreUnavailable(candidate_window::OVERFLOW_MESSAGE.into())
            })?;
        };

        let rrf_k = 60.0f64;
        let ranked_lane = |best: &BTreeMap<String, (f32, String)>| -> Vec<String> {
            let mut entries: Vec<(&String, &(f32, String))> = best.iter().collect();
            entries.sort_by(|a, b| {
                b.1 .0
                    .partial_cmp(&a.1 .0)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.0.cmp(b.0))
            });
            entries.into_iter().map(|(id, _)| id.clone()).collect()
        };
        let vector_ranked = ranked_lane(&vector_best);
        let keyword_ranked = ranked_lane(&keyword_best);
        let mut fused: BTreeMap<String, f64> = BTreeMap::new();
        for (rank, id) in vector_ranked.iter().enumerate() {
            *fused.entry(id.clone()).or_insert(0.0) += 1.0 / (rrf_k + (rank + 1) as f64);
        }
        for (rank, id) in keyword_ranked.iter().enumerate() {
            *fused.entry(id.clone()).or_insert(0.0) += 1.0 / (rrf_k + (rank + 1) as f64);
        }
        let mut ranked: Vec<(String, f64)> = fused.into_iter().collect();
        ranked.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });
        ranked.truncate(limit);

        Ok(ranked
            .into_iter()
            .map(|(id, score)| {
                let best_key = keyword_best
                    .get(&id)
                    .map(|(_, k)| k.clone())
                    .or_else(|| vector_best.get(&id).map(|(_, k)| k.clone()));
                let evidence = best_key.as_deref().and_then(evidence_from_item_key);
                CorpusContentHit {
                    id: id.clone(),
                    score: score as f32,
                    keyword_score: keyword_best.get(&id).map(|(s, _)| *s),
                    vector_score: vector_best.get(&id).map(|(s, _)| *s),
                    evidence,
                }
            })
            .collect())
    }
}
