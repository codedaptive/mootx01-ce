//! `execute_contradiction_proposal`: one contradiction proposal, filed and rendered.

use super::*;

pub(super) fn execute_contradiction_proposal(
    request: crate::v2::contradictions::V2ContradictionProposalRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    analyses: &Arc<Mutex<crate::v2::contradictions::V2ContradictionAnalysisCache>>,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    let write_meta = packet_meta(meta, crate::v2::operation::V2OperationEffect::Write);
    if request.estate_id.is_some_and(|id| id != selected_memory_list_estate_id(registry)) {
        return Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_PROPOSE_TOOL, "invalid_argument",
            "The requested estate is not available to this caller.", false, &write_meta,
        ));
    }
    let mut analyses = match analyses.lock() {
        Ok(analyses) => analyses,
        Err(_) => return Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_PROPOSE_TOOL, "proposal_unavailable",
            "Contradiction proposal state is unavailable.", true, &write_meta,
        )),
    };
    let expires_at_ms = match analyses.expires_at_ms(&request.analysis_ref, now_millis) {
        Some(expires_at_ms) => expires_at_ms,
        None => return Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_PROPOSE_TOOL, "proposal_expired",
            "The contradiction analysis reference expired or was evicted; run the hunt again.", true, &write_meta,
        )),
    };
    let candidate_ids = request.candidate_ids.clone();
    match crate::v2::contradictions::execute_coordinator_proposal(
        &registry.default.coord, &registry.default.handle, &mut analyses, &request,
        &contradiction_binding(registry), now_millis,
    ) {
        Ok(statuses) => {
            let filed = json!({
                "analysis_ref": request.analysis_ref,
                "expires_at": epoch_millis_to_rfc3339(expires_at_ms),
                "candidates": candidate_ids.into_iter().zip(statuses).map(|(candidate_id, status)| {
                    let mut value = serde_json::to_value(status).expect("typed contradiction status serializes");
                    value.as_object_mut().expect("typed contradiction status is an object").insert("candidate_id".to_owned(), json!(candidate_id));
                    value
                }).collect::<Vec<_>>(),
            });
            // The confirmation drops the candidate ids, so the caller joins
            // rows to its `candidate_ids` by position.
            let reply = crate::v2::write_confirmation::V2ContradictionConfirmation::propose(arguments, &filed);
            crate::v2::render::success(crate::v2::contradictions::CONTRADICTION_PROPOSE_TOOL, &reply.data, &write_meta, &reply.text)
                .map_err(jsonrpc_internal)
        }
        Err(refusal) => Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_PROPOSE_TOOL, refusal.code,
            &refusal.message, refusal.retryable, &write_meta,
        )),
    }
}
