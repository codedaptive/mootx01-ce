//! One scoped-recall match row.

use genius_locus_kit::span_rerank::SpanRerankHit;

/// One scoped-recall match: the drawer, its room and body (for the same row
/// projection `moot_memory_search` uses), the fused score the question
/// search produced, and how the drawer entered the scope: `"hit"` (a cue
/// search hit), `"fact"` (the source of a seed fact, a fact the cue reached
/// by fact vector or by BM25), `"fact-match"` (a memory that states a seed
/// fact, by span vector) or `"tunnel"` (linked to a hit or a fact source).
/// A drawer reached by more than one route carries the first, in that order.
#[derive(Debug, Clone, PartialEq)]
pub struct ScopedMatch {
    pub id: String,
    /// The room display name of the drawer's parent node, resolved through
    /// GLK `try_resolve_drawer_node_names`; `""` when the node is unknown.
    pub room: String,
    pub content: String,
    pub score: f64,
    pub source: String,
    /// The GLK span hit of the recall hit this row came from: the best
    /// sub-span the span rerank stage found in it. `None` when the row has no
    /// recall hit, the hit was withheld (no drawer), or the hit carried none.
    pub span_hit: Option<SpanRerankHit>,
}
