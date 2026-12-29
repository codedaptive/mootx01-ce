// score: the stage's arithmetic, the best span cosine per head item, in span order.

use std::collections::HashMap;

use super::{dot_query, SpanRerankHit, SpanRerankInput, SpanRerankVector};

/// The stage's arithmetic over rows already read: the best span cosine per
/// head item against `query_vector`, in span order (cosine descending, ties
/// by `bm25_rank` ascending). The union-best fetch encodes the query and
/// reads the span rows once per question and hands both
/// here; this is the stage's only entry. An item with no rows, or an empty
/// query vector, produces no hit.
pub fn score(
    head: &[SpanRerankInput],
    query_vector: &[f32],
    rows: &HashMap<String, Vec<SpanRerankVector>>,
) -> Vec<SpanRerankHit> {
    if head.is_empty() || query_vector.is_empty() {
        return Vec::new();
    }
    let mut hits: Vec<SpanRerankHit> = Vec::new();
    for input in head {
        let Some(spans) = rows.get(&input.item_id) else { continue };
        let mut best: Option<SpanRerankHit> = None;
        for span in spans {
            // A row whose dimension disagrees with the query vector is not this
            // model's row; it cannot be scored and is skipped.
            if span.int8.len() != query_vector.len() {
                continue;
            }
            let cosine = dot_query(query_vector, &span.int8, span.scale);
            // Strictly greater keeps the lowest span index on an exact tie, so
            // the pick is deterministic.
            if best.as_ref().map_or(true, |b| cosine > b.cosine) {
                best = Some(SpanRerankHit {
                    item_id: input.item_id.clone(),
                    best_span_index: span.index,
                    best_span_start: span.start_word,
                    best_span_end: span.end_word,
                    cosine,
                    bm25_rank: input.bm25_rank,
                    content_version: span.content_version.clone(),
                });
            }
        }
        if let Some(best) = best {
            hits.push(best);
        }
    }
    hits.sort_by(|a, b| {
        b.cosine
            .partial_cmp(&a.cosine)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.bm25_rank.cmp(&b.bm25_rank))
    });
    hits
}
