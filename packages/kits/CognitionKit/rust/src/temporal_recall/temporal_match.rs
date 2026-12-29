//! One temporal-recall match row.

use genius_locus_kit::span_rerank::SpanRerankHit;

/// One temporal-recall match.
#[derive(Debug, Clone, PartialEq)]
pub struct TemporalMatch {
    pub id: String,
    pub room: String,
    pub content: String,
    /// UTC ISO8601 event time, None when the drawer carried none.
    pub event_time: Option<String>,
    pub in_window: bool,
    /// Sliding-window distance: 0 = inside the stated window; n = inside
    /// only after widening by ±n days; None = outside every padded window
    /// (loose-mode tail rows only).
    pub pad_days: Option<i64>,
    /// The GLK span hit of the recall hit this row came from: the best
    /// sub-span the span rerank stage found in it. `None` when the row has no
    /// recall hit, the hit was withheld (no drawer), or the hit carried none.
    pub span_hit: Option<SpanRerankHit>,
}
