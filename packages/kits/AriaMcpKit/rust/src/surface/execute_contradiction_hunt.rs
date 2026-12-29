//! `execute_contradiction_hunt`: one contradiction hunt, run and rendered.

use super::*;

pub(super) fn execute_contradiction_hunt(
    request: crate::v2::contradictions::V2ContradictionHuntRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    analyses: &Arc<Mutex<crate::v2::contradictions::V2ContradictionAnalysisCache>>,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    // Effect write: the mutation inventory lists the hunt (it retains an
    // analysis for moot_propose_contradictions), and the catalog effect of
    // every listed tool is write.
    let meta = &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write);
    if request.estate_id.is_some_and(|id| id != selected_memory_list_estate_id(registry)) {
        return Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_HUNT_TOOL, "invalid_argument",
            "The requested estate is not available to this caller.", false, meta,
        ));
    }
    let mut analyses = match analyses.lock() {
        Ok(analyses) => analyses,
        Err(_) => return Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_HUNT_TOOL, "analysis_unavailable",
            "Contradiction analysis state is unavailable.", true, meta,
        )),
    };
    let result = crate::v2::contradictions::execute_coordinator_hunt(
        &registry.default.coord, &registry.default.handle, &mut analyses,
        contradiction_binding(registry), request.limit.unwrap_or(50), now_millis,
    );
    match result {
        Ok(result) => {
            let evidence = match crate::v2::contradictions::coordinator_candidate_evidence(
                &registry.default.coord,
                &registry.default.handle,
                &result.candidates,
            ) {
                Ok(evidence) => evidence,
                Err(_) => return Ok(contradiction_refusal(
                    crate::v2::contradictions::CONTRADICTION_HUNT_TOOL, "analysis_unavailable",
                    "Contradiction evidence changed before it could be rendered; run the hunt again.", true, meta,
                )),
            };
            let analysis = json!({
                    "analysis_ref": result.analysis_ref,
                    "expires_at": epoch_millis_to_rfc3339(result.expires_at_ms),
                    "candidates": evidence.into_iter().map(|candidate| json!({
                        "candidate_id": candidate.candidate_id,
                        "reason": candidate.reason,
                        "source": contradiction_endpoint(candidate.source_memory_id, candidate.source_excerpt, candidate.source_event_time),
                        "target": contradiction_endpoint(candidate.target_memory_id, candidate.target_excerpt, candidate.target_event_time),
                    })).collect::<Vec<_>>(),
                });
            let reply = crate::v2::write_confirmation::V2ContradictionConfirmation::hunt(arguments, &analysis);
            crate::v2::render::success(crate::v2::contradictions::CONTRADICTION_HUNT_TOOL, &reply.data, meta, &reply.text)
                .map_err(jsonrpc_internal)
        }
        Err(_) => Ok(contradiction_refusal(
            crate::v2::contradictions::CONTRADICTION_HUNT_TOOL, "analysis_unavailable",
            "Contradiction analysis is unavailable.", true, meta,
        )),
    }
}

/// One end of a contradiction: the memory, its excerpt, and when its event
/// happened (every row the AI picks from carries it).
fn contradiction_endpoint(memory_id: String, excerpt: String, event_time: i64) -> serde_json::Value {
    json!({
        "memory_id": memory_id.clone(),
        "excerpt": excerpt,
        "event_time": crate::result_composer::iso8601_flex(event_time),
        "fetch": {
            "tool": crate::v2::core_memory::MEMORY_GET_TOOL,
            "arguments": {"memory_id": memory_id},
        },
    })
}
