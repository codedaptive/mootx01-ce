// score.rs: `score`, the primary scoring entry point.

use super::{capped_text, cosine_similarity, sub_span_ranges, SubSpanBudget, SubSpanScoringOutcome};
use crate::content::CorpusContentSource;
use std::collections::HashMap;
use synapsekit::EmbeddingProvider;

/// Compute sub-span max-cosine scores for a candidate set under a budget.
///
/// For each candidate content ID in `candidate_ids`, in that order:
///   1. Resolves `effective_dense_text` via `source.records_for(ids)`.
///   2. Cuts the text at `budget.max_record_bytes` on a scalar boundary.
///   3. Segments the text into token-window sub-spans using the
///      alphanumeric-run rule (`sub_span_ranges` — cross-port identical).
///   4. Embeds each sub-span via `provider.embed_float` while the aggregate
///      window budget lasts.
///   5. Computes cosine similarity against the pre-embedded `query`.
///   6. Returns the MAX cosine across the embedded sub-spans, normalized to
///      [0,1] using `(cosine + 1) / 2` — the same convention as the dense lane.
///
/// Candidates absent from the source, candidates where `embed_float` returns
/// `Err`, and candidates whose text has no alphanumeric tokens are not
/// included in the returned scores (they contribute 0.0 implicitly). A
/// candidate the budget reached only partway is scored over the windows it
/// got; a candidate the budget did not reach at all is listed in
/// `unscored_ids`.
///
/// # Parameters
/// - `query`: The query text. Embedded once via `provider.embed_float`.
/// - `candidate_ids`: Content IDs in priority order: the budget serves the
///   front of the slice first.
/// - `source`: The content source for resolving `effective_dense_text`.
/// - `provider`: The embedding provider for query and sub-span vectors.
/// - `window_tokens`: Tokens per sub-span window.
/// - `overlap_tokens`: Token overlap between windows.
/// - `budget`: The per-record byte cap and the aggregate window budget.
pub fn score(
    query: &str,
    candidate_ids: &[&str],
    source: &dyn CorpusContentSource,
    provider: &dyn EmbeddingProvider,
    window_tokens: usize,
    overlap_tokens: usize,
    budget: SubSpanBudget,
) -> SubSpanScoringOutcome {
    if query.is_empty() || candidate_ids.is_empty() {
        return SubSpanScoringOutcome::default();
    }

    // Embed the query once. If the provider opts out of the float lane, return empty.
    let query_vec = match provider.embed_float(query) {
        Ok(v) if !v.is_empty() => v,
        _ => return SubSpanScoringOutcome::default(),
    };

    // Batch-resolve content records. Falls back to N serial record() calls
    // via the CorpusContentSource default implementation.
    let records = match source.records_for(candidate_ids) {
        Ok(r) => r,
        Err(_) => return SubSpanScoringOutcome::default(),
    };

    let mut outcome = SubSpanScoringOutcome {
        scores: HashMap::with_capacity(records.len()),
        ..SubSpanScoringOutcome::default()
    };
    // The candidate slice, not the record map, drives the walk: the map has
    // no order, and the budget must reach the caller's first candidates first.
    for &id in candidate_ids {
        let Some(record) = records.get(id) else { continue };
        let text = capped_text(record.effective_dense_text(), budget.max_record_bytes);
        if text.is_empty() {
            continue;
        }
        if outcome.windows_embedded >= budget.max_windows {
            // Budget exhausted by an earlier candidate: this one keeps its
            // stored signals. The ranges are not computed; the text is
            // non-empty, which is the condition the caller can act on.
            outcome.truncated = true;
            outcome.unscored_ids.push(id.to_string());
            continue;
        }
        let ranges = sub_span_ranges(text, window_tokens, overlap_tokens);
        if ranges.is_empty() {
            continue;
        }
        let text_bytes = text.as_bytes();
        let mut max_norm: f32 = 0.0;
        let mut embedded_here = 0usize;
        for (span_start, span_length) in &ranges {
            if outcome.windows_embedded >= budget.max_windows {
                outcome.truncated = true;
                break;
            }
            let lo = *span_start;
            let hi = lo + span_length;
            // Byte-range guard (should always hold for well-formed input).
            if hi > text_bytes.len() {
                continue;
            }
            let span_text = match std::str::from_utf8(&text_bytes[lo..hi]) {
                Ok(s) => s,
                Err(_) => continue,
            };
            outcome.windows_embedded += 1;
            embedded_here += 1;
            let span_vec = match provider.embed_float(span_text) {
                Ok(v) if !v.is_empty() => v,
                _ => continue,
            };
            let cosine = cosine_similarity(&query_vec, &span_vec);
            // Normalize cosine ∈ [−1, 1] to [0, 1]: same convention as the
            // dense lane in RecallDirector (`(similarity + 1) / 2`).
            let norm = f32::max(0.0, f32::min(1.0, (cosine + 1.0) / 2.0));
            if norm > max_norm {
                max_norm = norm;
            }
        }
        if embedded_here == 0 {
            outcome.unscored_ids.push(id.to_string());
            continue;
        }
        if max_norm > 0.0 {
            outcome.scores.insert(id.to_string(), max_norm);
        }
    }
    outcome
}
