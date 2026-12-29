//! `execute_synthesize`: one synthesis on the selected estate, with its wire data.

use super::*;

pub(super) fn execute_synthesize(
    request: crate::v2::orchestration::V2SynthesizeRequest,
    registry: &crate::estate_registry::EstateRegistry,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    let service = crate::v2::orchestration::V2OrchestrationService::new(
        registry.default.estate_id,
        crate::v2::orchestration_lower::SelectedOrchestrationLower::new(registry),
    );
    match service.synthesize(request, now_millis) {
        Ok(data) => crate::v2::render::success(
            "moot_synthesize",
            &synthesis_json(data),
            meta,
            &format!("moot_synthesize completed for selected estate {}.", registry.default.estate_id),
        ).map_err(jsonrpc_internal),
        Err(error) => Ok(crate::v2::render::refusal(
            "moot_synthesize",
            &crate::v2::render::V2OperationalRefusal {
                code: match error {
                    crate::v2::orchestration::V2OrchestrationFailure::EstateUnavailable => "estate_unavailable",
                    crate::v2::orchestration::V2OrchestrationFailure::InvalidCue => "invalid_argument",
                    _ => "orchestration_unavailable",
                }.to_owned(),
                message: match error {
                    crate::v2::orchestration::V2OrchestrationFailure::InvalidCue =>
                        "query contains no usable terms (all tokens are stopwords or too short); provide distinctive words to ground on".to_owned(),
                    _ => orchestration_unavailable_message::ORCHESTRATION_UNAVAILABLE_MESSAGE.to_owned(),
                },
                // A bad cue is the caller's to fix; the same call will not
                // start working.
                retryable: !matches!(error, crate::v2::orchestration::V2OrchestrationFailure::InvalidCue),
                recovery: None,
            },
            meta,
        )),
    }
}

fn synthesis_json(data: crate::v2::orchestration::V2SynthesisData) -> serde_json::Value {
    let results = data.results.into_iter().map(|memory| {
        let memory_id = memory.memory_id.to_string();
        let mut value = json!({
            "memory_id": memory_id,
            "fetch": {"tool":"moot_memory_get","arguments":{"memory_id":memory.memory_id.to_string()}},
        });
        let object = value.as_object_mut().expect("synthesis memory is an object");
        if let Some(subject) = memory.subject { object.insert("subject".to_owned(), json!(subject)); }
        if let Some(score) = memory.score { object.insert("score".to_owned(), json!(score)); }
        if let Some(provenance) = memory.provenance { object.insert("provenance".to_owned(), json!(provenance)); }
        if let Some(context) = memory.context { object.insert("context".to_owned(), json!(context)); }
        if let Some(excerpt) = memory.excerpt { object.insert("excerpt".to_owned(), json!(excerpt)); }
        value
    }).collect::<Vec<_>>();
    let mut value = json!({"summary":data.summary,"results":results});
    if let Some(cues) = data.cues {
        value.as_object_mut().expect("synthesis data is an object")
            .insert("cues".to_owned(), json!(cues));
    }
    value
}
