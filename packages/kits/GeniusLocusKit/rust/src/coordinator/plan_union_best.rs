//! `EstateCoordinator::plan_union_best`: The plan of one union-best request (RECALL-PLAN-01 § 2):
//! the manifest's formula, parameters and by-door word, the registered lanes, the developer log,
//! the span source (none while the span-encoder lane is dead, `span_rerank_source`).

use super::*;

impl EstateCoordinator {
    /// The plan of one union-best request (RECALL-PLAN-01 § 2): the
    /// manifest's formula, parameters and by-door word, the registered lanes,
    /// the developer log, the span source (none while the span-encoder lane
    /// is dead, `span_rerank_source`). `request` carries the provisioned
    /// lane weights.
    pub(crate) fn plan_union_best(
        &self, handle: &EstateHandle, estate: &locus_kit::estate::Estate, request: &GLKRecallRequest,
        frontier_k: usize, bm25_list_cap: usize,
    ) -> crate::recall_plan::RecallFetchPlan {
        let (manifest_formula, manifest_parameters) = provisioned_recall_formula(estate, &request.frame);
        let has_text = request.query_text.as_deref().is_some_and(|t| !t.is_empty());
        let corpus_present = self.corpus_kits.contains_key(handle);
        let vector_present = self.vector_stores.contains_key(handle);
        let shape = request.recall_shape.as_ref();
        let lexical_depth = self.lexical_depth();
        let inputs = crate::recall_plan::PlanInputs {
            frontier_k,
            lexical_depth,
            scoring: request.scoring,
            hydration: request.frame.hydration_level,
            shape_formula: shape.and_then(|s| s.resolved_formula()),
            shape_parameters: shape.map(|s| s.formula_parameters.clone()).unwrap_or_default(),
            door: request.door.clone(),
            by_door: provisioned_recall_formula_by_door(estate, &request.frame),
            manifest_formula,
            manifest_parameters,
            developer_log: self.developer_log_target_for_door(handle, request.door.as_deref()).is_some(),
            rerank_apply: request.rerank_directive.as_ref().is_some_and(|d| d.action == RerankAction::Apply),
            corpus_present,
            vector_store_present: vector_present,
            has_query_text: has_text,
            // This port embeds the query inside the fetch: the engram is
            // present whenever the corpus can embed the text.
            query_engram_present: corpus_present && vector_present && has_text,
            query_fingerprint_present: vector_present && has_text,
            scope_named: names_wing_scope(&request.frame.filter_chain),
            span_available: self.span_rerank_source(handle).is_some()
                && RecallShape::weight_or_default(&request.recall_shape, RecallShape::SIGNAL_ENCODER) != 0.0,
            fetch_key: crate::recall_plan::RecallFetchKey::new(
                handle.estate_uuid, request, frontier_k, bm25_list_cap, lexical_depth,
                binary_metric_for(shape), float_metric_for(shape)),
        };
        crate::recall_plan::RecallFetchPlan::make(&inputs)
    }
}
