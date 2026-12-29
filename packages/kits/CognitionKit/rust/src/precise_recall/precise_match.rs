//! One precise-recall match row.

use genius_locus_kit::span_rerank::SpanRerankHit;

/// One precise-recall match: the drawer's id, its room (for serialization in
/// the same shape `moot_memory_search` uses), the content, the precision
/// score it was ranked by, the event time, and the GLK span hit.
#[derive(Debug, Clone, PartialEq)]
pub struct PreciseMatch {
    /// The drawer's stable row id.
    pub id: String,
    /// The room's display name (resolved from the drawer's parent node); "" when the node is unknown.
    pub room: String,
    /// The drawer's content.
    pub content: String,
    /// The precision score this drawer was ranked by, in `[0, 1]`. The value
    /// is `candidate.precision_score`, which is the composition score that drove
    /// the re-rank (not the coarse fusion score). The composition does not
    /// re-score after ranking; this field is informational.
    pub score: f64,
    /// When the memory's event happened (the drawer's `event_time`, epoch
    /// millis), so every list handed to the AI carries the time it can pick
    /// by (ruling 2026-09-28). `None` only when the hit carried no drawer;
    /// never substituted.
    pub event_time: Option<i64>,
    /// The GLK span hit of the recall hit this row came from: the best
    /// sub-span the span rerank stage found in it. `None` when the row has no
    /// recall hit, the hit was withheld (no drawer), or the hit carried none.
    pub span_hit: Option<SpanRerankHit>,
}
