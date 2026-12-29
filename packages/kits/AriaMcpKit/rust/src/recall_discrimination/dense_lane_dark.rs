//! `dense_lane_dark`: whether a ranking is lexical-only for the discrimination cap.

/// Whether this ranking is lexical-only for the purposes of the discrimination
/// cap: the estate has no span rerank stage registered. The span stage is the
/// one dense provider in the product, so its absence is the
/// whole predicate; with a stage registered the encoder reorders the lexical
/// head and the ranking carries a semantic signal.
pub fn dense_lane_dark(span_rerank_registered: bool) -> bool {
    !span_rerank_registered
}
