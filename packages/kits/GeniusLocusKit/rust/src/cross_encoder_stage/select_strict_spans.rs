// select_strict_spans: strict source spans rebuilt from validated stored rows.

use corpus_kit::encoder::spanner;

use crate::span_rerank::{dot_query, StrictSpanRerankVector};

use super::reason;

/// Rebuild strict source spans from validated stored rows.  Unlike
/// `select_spans`, this never falls back to Spanner and rejects stale,
/// malformed, or dimension-mismatched rows before the classifier sees a pair.
pub fn select_strict_spans(
    content: &str,
    rows: &[StrictSpanRerankVector],
    query: &[f32],
    limit: usize,
    expected_content_version: &str,
) -> Result<Vec<String>, &'static str> {
    if rows.is_empty() || limit == 0 {
        return Err(reason::STRICT_SPANS_UNAVAILABLE);
    }
    let words = spanner::words(content);
    if words.is_empty() {
        return Err(reason::STRICT_SPANS_UNAVAILABLE);
    }
    let mut ranked: Vec<(&StrictSpanRerankVector, f32)> = rows
        .iter()
        .map(|row| {
            if row.content_version != expected_content_version
                || row.vector.int8.len() != query.len()
                || !row.vector.scale.is_finite()
                || row.vector.scale <= 0.0
                || row.vector.start_word >= row.vector.end_word
                || row.vector.end_word > words.len()
            {
                return Err(if row.content_version != expected_content_version { reason::STRICT_SPANS_STALE } else { reason::STRICT_SPANS_UNAVAILABLE });
            }
            Ok((row, dot_query(query, &row.vector.int8, row.vector.scale)))
        })
        .collect::<Result<_, _>>()?;
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.vector.index.cmp(&b.0.vector.index)));
    let spans: Vec<String> = ranked
        .iter()
        .take(limit)
        .map(|(row, _)| words[row.vector.start_word..row.vector.end_word].join(" "))
        .collect();
    if spans.is_empty() { Err(reason::STRICT_SPANS_UNAVAILABLE) } else { Ok(spans) }
}
