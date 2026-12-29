use std::collections::HashMap;

use genius_locus_kit::recall::RecallHit;
use genius_locus_kit::span_rerank::SpanRerankHit;

use super::hit_span;

/// The span hits of `hits` by hit id, for recipes whose rows are rebuilt away
/// from their hits. Only hits for which [`hit_span`] is `Some` enter; the first
/// such hit per id wins.
pub(crate) fn span_hits_by_id<'a>(
    hits: impl IntoIterator<Item = &'a RecallHit>,
) -> HashMap<String, SpanRerankHit> {
    let mut out = HashMap::new();
    for hit in hits {
        if let Some(span) = hit_span(hit) {
            out.entry(hit.id.clone()).or_insert(span);
        }
    }
    out
}
