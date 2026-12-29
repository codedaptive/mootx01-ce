//! One connected-recall match row.

use genius_locus_kit::span_rerank::SpanRerankHit;

/// One connected-recall match.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectedMatch {
    pub id: String,
    /// Display name of the drawer's parent room; "" when the parent node id
    /// is unknown to the estate.
    pub room: String,
    pub content: String,
    /// Which lane(s) surfaced this match: "anchor", "walk", or "both".
    pub source: String,
    /// The GLK span hit of the anchor recall hit this row came from: the best
    /// sub-span the span rerank stage found in it. `None` for a walk-only row
    /// (no recall hit), and when the hit was withheld (no drawer) or carried
    /// none.
    pub span_hit: Option<SpanRerankHit>,
}
