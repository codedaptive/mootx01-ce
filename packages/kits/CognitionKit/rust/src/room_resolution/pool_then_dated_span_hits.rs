use std::collections::HashMap;

use genius_locus_kit::recall::RecallHit;
use genius_locus_kit::span_rerank::SpanRerankHit;

use super::span_hits_by_id;

/// The span hits of a pool and a dated grab by hit id: [`span_hits_by_id`] of
/// `pool`, then each span of `dated` whose id has none yet. A pool span wins; a
/// pool hit with no span (or no drawer) takes the dated hit's span for its id,
/// and ids only the dated grab returned are added.
pub(crate) fn pool_then_dated_span_hits(
    pool: &[RecallHit],
    dated: &[RecallHit],
) -> HashMap<String, SpanRerankHit> {
    let mut out = span_hits_by_id(pool);
    for (id, span) in span_hits_by_id(dated) {
        out.entry(id).or_insert(span);
    }
    out
}
