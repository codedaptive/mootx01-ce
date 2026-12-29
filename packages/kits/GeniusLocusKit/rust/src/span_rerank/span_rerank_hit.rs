// SpanRerankHit: one span hit, the item's best span and its cosine.

/// One span hit: the item's best span under the active model and its cosine.
/// The span bounds and the best span row's content version ride the returned
/// `RecallHit`, so `RecallHit::span_text` can cut the evidence snippet
/// (sheet §9) from the hydrated content without re-deriving the spans.
#[derive(Debug, Clone, PartialEq)]
pub struct SpanRerankHit {
    pub item_id: String,
    pub best_span_index: u32,
    pub best_span_start: usize,
    pub best_span_end: usize,
    pub cosine: f32,
    /// The item's 1-based rank in the lexical head the stage read
    /// (`SpanRerankInput.bm25_rank`). The packager's lane-agreement margin
    /// compares this order with the span order.
    pub bm25_rank: usize,
    /// The best span row's `content_version`, copied from the row.
    pub content_version: String,
}
