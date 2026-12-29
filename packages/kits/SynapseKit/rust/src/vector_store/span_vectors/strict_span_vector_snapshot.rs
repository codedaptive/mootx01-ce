//! `StrictSpanVectorSnapshot`: a strict read of span rows under one serving generation.

use super::*;

/// An all-or-nothing read receipt for strict transcript rerank.
///
/// `serving_generation` pins the exact serving lane read by `rows`; callers
/// revalidate this receipt immediately before treating a strict rerank as
/// applied. `malformed_rows` retains evidence which the tolerant
/// `span_vectors` API deliberately omits.
#[derive(Debug, Clone, PartialEq)]
pub struct StrictSpanVectorSnapshot {
    pub model_id: String,
    pub serving_generation: i64,
    pub rows: BTreeMap<String, Vec<SpanVectorRow>>,
    pub malformed_rows: Vec<StrictSpanVectorMalformedRow>,
}
