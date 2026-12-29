//! `EstateCoordinator::recall_scored_corpus_only_without_corpus`: The CorpusOnly recall when no
//! corpus is registered: refused under FailClosed, the LocusOnly recall under AllowDegraded.

use super::*;

impl EstateCoordinator {
    /// The CorpusOnly recall with no corpus registered, whatever vector store
    /// is: both vector lanes read a query compiled under the corpus (Lane A
    /// embeds through it; Lane B runs only beside it), so no corpus lane can
    /// run (Swift recallCorpusOnly's guard).
    ///
    ///   FailClosed: the request asked for the corpus lane and forbade a
    ///   fallback. Return an error rather than locus hits the caller did
    ///   not request and may not be authorised to see here.
    ///
    ///   AllowDegraded: the LocusOnly recall under a LocusOnly plan, with
    ///   the caller's request unchanged on the result. Its scoring-fallback
    ///   stages are named for the mode the caller asked for, and
    ///   "corpusOnly.degraded" leads so the caller sees the corpus lane
    ///   was missing.
    pub(super) fn recall_scored_corpus_only_without_corpus(
        estate: &locus_kit::estate::Estate,
        request: GLKRecallRequest,
        plan: RecallPlan,
        now: i64,
        // The estate's tombstone filter (`live_content_filter`); passed in
        // because this associated function has no coordinator to read it from.
        live: crate::live_content_filter::LiveContentFilter,
    ) -> Result<GLKRecallResult, VerbDispatchError> {
        if request.fallback == crate::recall::RecallFallbackPolicy::FailClosed {
            return Err(VerbDispatchError::RecallLaneUnavailable {
                lane: crate::recall::RecallLane::Corpus,
            });
        }
        let degraded_plan = RecallPlan { effective_mode: GLKRecallMode::LocusOnly, ..plan };
        let mut result = Self::recall_scored_locus_only(estate, request, degraded_plan, now, live)?;
        let remapped = result.degraded_stages.into_iter().map(|stage| match stage.as_str() {
            "locusOnly.matrixAware" => "corpusOnly.matrixAware".to_string(),
            "locusOnly.discriminative" => "corpusOnly.discriminative".to_string(),
            _ => stage,
        });
        result.degraded_stages = std::iter::once("corpusOnly.degraded".to_string()).chain(remapped).collect();
        Ok(result)
    }
}
