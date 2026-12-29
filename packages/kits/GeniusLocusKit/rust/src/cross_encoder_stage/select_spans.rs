// select_spans: up to a limit of span texts of one candidate, in scoring order.

use corpus_kit::encoder::spanner;

use crate::span_rerank::{dot_query, SpanRerankVector};

/// Up to `limit` span texts of one candidate, in the order the scorer should
/// see them.
///
/// With stored span rows and a query vector (the registered span encoder's),
/// the rows are ranked by their int8 cosine against the query (`dot_query`,
/// ties by span index) and the best `limit` are rebuilt from the content's
/// word list by `[start_word, end_word)`. Without rows or a vector the
/// content is windowed with the spanner (`window_words` / `overlap_divisor`,
/// at most `limit` spans), so a record whose span rows have not drained yet
/// is still scored. Empty spans are dropped; an empty content yields no
/// spans (unscored).
pub fn select_spans(
    content: &str,
    rows: Option<&[SpanRerankVector]>,
    query_vector: Option<&[f32]>,
    limit: usize,
    window_words: usize,
    overlap_divisor: usize,
) -> Vec<String> {
    if limit == 0 {
        return Vec::new();
    }
    let words = spanner::words(content);
    if words.is_empty() {
        return Vec::new();
    }
    let text = |start: usize, end: usize| -> Option<String> {
        let lo = start.min(words.len());
        let hi = end.min(words.len()).max(lo);
        (hi > lo).then(|| words[lo..hi].join(" "))
    };
    if let (Some(rows), Some(query)) = (rows, query_vector) {
        if !rows.is_empty() && !query.is_empty() {
            let mut ranked: Vec<(&SpanRerankVector, f32)> = rows
                .iter()
                .filter(|row| row.int8.len() == query.len())
                .map(|row| (row, dot_query(query, &row.int8, row.scale)))
                .collect();
            ranked.sort_by(|a, b| {
                b.1.partial_cmp(&a.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.0.index.cmp(&b.0.index))
            });
            let texts: Vec<String> = ranked
                .iter()
                .take(limit)
                .filter_map(|(row, _)| text(row.start_word, row.end_word))
                .collect();
            if !texts.is_empty() {
                return texts;
            }
        }
    }
    spanner::spans(words.len(), window_words, overlap_divisor, limit)
        .into_iter()
        .take(limit)
        .filter_map(|(start, end)| text(start, end))
        .collect()
}
