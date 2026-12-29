// score_sub_spans.rs: `Corpus::score_sub_spans`, scores a document's sub-spans against a query.

use super::*;

impl Corpus {
    /// Compute sub-span max-cosine scores for a source ID set under a budget.
    ///
    /// Uses the chunk-based path: for each source ID, in the caller's order, fetches
    /// all chunks from `bundle_store`, concatenates their text in
    /// `start_offset` order, cuts the body at `budget.max_record_bytes` on a
    /// scalar boundary, and scores its sub-spans while the aggregate window
    /// budget lasts (`sub_span_scoring::SubSpanBudget`).
    ///
    /// This is the older chunk-based Corpus path. The `CorpusContentEngine`
    /// path (`score_sub_spans` on the engine) is preferred for GLK usage and
    /// gets `effective_dense_text` (dual-text capability). The Corpus path
    /// uses raw chunk text.
    ///
    /// Candidates absent from the bundle store, providers that return Err on
    /// `embed_float`, and sources with no alphanumeric tokens are not included
    /// in the returned scores; sources the aggregate window budget did not
    /// reach are listed in `unscored_ids`.
    pub fn score_sub_spans(
        &self,
        query: &str,
        source_ids: &[&str],
        budget: crate::sub_span_scoring::SubSpanBudget,
    ) -> crate::sub_span_scoring::SubSpanScoringOutcome {
        use crate::sub_span_scoring::SubSpanScoringOutcome;
        if query.is_empty() || source_ids.is_empty() {
            return SubSpanScoringOutcome::default();
        }

        // Embed the query once. If the provider has no float lane, return empty.
        let default_slot = self.default_slot();
        let guard = match default_slot.handle.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        let query_vec = match guard.provider().embed_float(query) {
            Ok(v) if !v.is_empty() => v,
            _ => return SubSpanScoringOutcome::default(),
        };

        let mut outcome = SubSpanScoringOutcome {
            scores: HashMap::with_capacity(source_ids.len()),
            ..SubSpanScoringOutcome::default()
        };
        for &source_id in source_ids {
            // Fetch chunks, sort by start_offset (the natural ingest order).
            let mut chunks = match self.bundle_store.chunks_for_source(source_id, None) {
                Ok(cs) => cs,
                Err(_) => continue,
            };
            if chunks.is_empty() {
                continue;
            }
            chunks.sort_by_key(|c| c.start_offset);

            // Concatenate chunk texts. Each chunk already contributes its own
            // text boundary; separate with a single space so sub-spans don't
            // run across chunk junctions unexpectedly.
            let combined: String = chunks
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            let combined =
                crate::sub_span_scoring::capped_text(&combined, budget.max_record_bytes);

            if combined.is_empty() {
                continue;
            }
            if outcome.windows_embedded >= budget.max_windows {
                // Budget exhausted by an earlier source: this one keeps its
                // stored signals.
                outcome.truncated = true;
                outcome.unscored_ids.push(source_id.to_string());
                continue;
            }

            let ranges = crate::sub_span_scoring::sub_span_ranges(
                combined,
                crate::sub_span_scoring::DEFAULT_WINDOW_TOKENS,
                crate::sub_span_scoring::DEFAULT_OVERLAP_TOKENS,
            );
            if ranges.is_empty() {
                continue;
            }

            let combined_bytes = combined.as_bytes();
            let mut max_norm: f32 = 0.0;
            let mut embedded_here = 0usize;
            for (span_start, span_length) in &ranges {
                if outcome.windows_embedded >= budget.max_windows {
                    outcome.truncated = true;
                    break;
                }
                let lo = *span_start;
                let hi = lo + span_length;
                if hi > combined_bytes.len() {
                    continue;
                }
                let span_text = match std::str::from_utf8(&combined_bytes[lo..hi]) {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                outcome.windows_embedded += 1;
                embedded_here += 1;
                let span_vec = match guard.provider().embed_float(span_text) {
                    Ok(v) if !v.is_empty() => v,
                    _ => continue,
                };
                let cosine = crate::sub_span_scoring::cosine_similarity(&query_vec, &span_vec);
                let norm = f32::max(0.0, f32::min(1.0, (cosine + 1.0) / 2.0));
                if norm > max_norm {
                    max_norm = norm;
                }
            }
            if embedded_here == 0 {
                outcome.unscored_ids.push(source_id.to_string());
                continue;
            }
            if max_norm > 0.0 {
                outcome.scores.insert(source_id.to_string(), max_norm);
            }
        }
        outcome
    }
}
