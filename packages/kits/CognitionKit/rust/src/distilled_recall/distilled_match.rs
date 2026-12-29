//! One distilled-recall match row.

use genius_locus_kit::span_rerank::SpanRerankHit;

/// One hit from distilled recall: an original drawer (exact-search geometry),
/// hydrated with its inline distilled representation.
#[derive(Debug, Clone, PartialEq)]
pub struct DistilledMatch {
    /// Source drawer UUID from the estate. `moot_memory_get` on this id returns
    /// the full body.
    pub id: String,
    /// The hydrated payload: the inline distilled rendering of the row's
    /// verbatim content, produced at read time by ContextDistillLib.
    pub text: String,
    /// Per-hit token estimate for context budgeting. Always present —
    /// every row renders inline, so there is no fallback without a count.
    pub token_count: i64,
    /// Estimator over the record's full `content`: the original-body cost
    /// the ARIA surface sums over the rows it emits. Never summed here.
    pub original_token_count: i64,
    /// The exact-search fusion score that ranked this hit.
    pub score: f64,
    /// The room node id of the source drawer (callers resolve display
    /// names through the node tree exactly as `moot_memory_search` does).
    pub parent_node_id: String,
    /// The GLK span hit of the recall hit this row came from: the best
    /// sub-span the span rerank stage found in it. `None` when the row has no
    /// recall hit, the hit was withheld (no drawer), or the hit carried none.
    pub span_hit: Option<SpanRerankHit>,
}
