use genius_locus_kit::recall::RecallHit;
use genius_locus_kit::span_rerank::SpanRerankHit;

/// The GLK span hit a recipe row carries for `hit`: the hit's own span hit,
/// or `None` when the hit was withheld (no drawer) or carried none.
pub(crate) fn hit_span(hit: &RecallHit) -> Option<SpanRerankHit> {
    hit.drawer.as_ref().and_then(|_| hit.span_hit.clone())
}
