// GLKSubSpanScoring: whether the step 5.8 sub-span dense refinement runs.

/// Whether the unionBest matrixAware pipeline runs the step 5.8 sub-span
/// dense refinement (`CorpusContentEngine::score_sub_spans`) for a request.
///
/// Sub-span scoring is an additive-cost stage: transient sentence-window
/// embeddings for every candidate the `SubSpanBudget` admits, under the
/// coordinator lock. Ruling 2026-09-07: every non-minimum feature is a call
/// parameter with an explicit default chosen by the caller, and
/// additive-cost features default off. `GLKRecallRequest::new` sets `Off`;
/// every internal caller names its choice at the call site, and the switch
/// is not an ARIA argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GLKSubSpanScoring {
    /// Step 5.8 does not run: the dense column keeps the dense lane's
    /// whole-record cosine (0 for candidates the dense lane never ranked).
    Off,
    /// Step 5.8 runs when the other conditions hold (matrixAware scoring, a
    /// registered CorpusContentEngine, non-empty query text): the dense
    /// column becomes `max(dense, sub_span_max_cosine)` for every candidate
    /// scored inside the budget.
    On,
}
