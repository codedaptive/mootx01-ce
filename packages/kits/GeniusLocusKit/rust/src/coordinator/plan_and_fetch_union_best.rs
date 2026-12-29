//! `EstateCoordinator::plan_and_fetch_union_best`: Plan and fetch one union-best request with no
//! cache: the fetch tests' entry.

use super::*;

impl EstateCoordinator {
    /// Plan and fetch one union-best request with no cache: the fetch tests'
    /// entry. `request` is the caller's; the provisioned lane weights are
    /// merged here, and the BM25 list cap is the installed recall effort
    /// level's.
    pub fn plan_and_fetch_union_best(
        &self, handle: &EstateHandle, request: &GLKRecallRequest, now: i64,
    ) -> Result<(crate::recall_plan::RecallFetchPlan, crate::recall_fetch::RecallFetched), VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let request = Self::with_provisioned_lane_weights(estate, request.clone());
        let frontier_k = Self::frontier_k_for(&request);
        let bm25_list_cap = crate::recall_settings::bm25_list_cap(self.recall_settings.effective_effort(), frontier_k);
        let plan = self.plan_union_best(handle, estate, &request, frontier_k, bm25_list_cap);
        let preferences = self.preference_table(handle).ok();
        let span_source = self.span_rerank_source(handle);
        let seams = crate::recall_fetch::FetchSeams {
            corpus: self.corpus_kits.get(handle),
            vector: self.vector_stores.get(handle),
            span_source: span_source.as_ref(),
            preferences: preferences.as_ref(),
            force_vector_hamming_error: None,
            force_embed_error: None,
            force_pool_get_drawers_error: None,
            live: self.live_content_filter(handle),
        };
        let fetched = crate::recall_fetch::run(&plan, &request, estate, handle, now, &seams)?;
        Ok((plan, fetched))
    }
}
