//! `execute_dream`: one dreaming cycle on the selected estate, run and rendered.

use super::*;

pub(super) fn execute_dream(request: crate::v2::dream::V2DreamRequest, arguments: &serde_json::Value, registry: &crate::estate_registry::EstateRegistry, meta: &crate::v2::render::V2ResultMeta, now_millis: i64) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::dream::{V2DreamError, V2DreamService, V2DreamStatus, V2GeniusLocusDreamLower};
    let service = V2DreamService::new(SelectedDreamAuthority { registry, now_millis }, V2GeniusLocusDreamLower::new(Arc::clone(&registry.default.coord)));
    match service.execute(request) {
        Ok(result) if result.status == V2DreamStatus::Completed => {
            let receipt = serde_json::to_value(result.cycle.expect("completed dream receipt")).map_err(jsonrpc_internal)?;
            let reply = crate::v2::write_confirmation::V2DreamConfirmation::render(arguments, &receipt);
            crate::v2::render::success("moot_dream", &reply.data, &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write), &reply.text).map_err(jsonrpc_internal)
        }
        Ok(result) => Ok(crate::v2::render::refusal("moot_dream", &crate::v2::render::V2OperationalRefusal { code: format!("dream_{:?}", result.status).to_lowercase(), message: "The dreaming cycle did not complete.".to_owned(), retryable: true, recovery: None }, &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write))),
        Err(V2DreamError::Unavailable) => Ok(crate::v2::render::refusal("moot_dream", &crate::v2::render::V2OperationalRefusal { code: "dream_unavailable".to_owned(), message: "The selected estate could not complete its dreaming cycle.".to_owned(), retryable: true, recovery: None }, &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write))),
        Err(V2DreamError::OutcomeUnverified) => Ok(crate::v2::render::refusal("moot_dream", &crate::v2::render::V2OperationalRefusal { code: "outcome_unverified".to_owned(), message: "The dreaming outcome could not be revalidated.".to_owned(), retryable: false, recovery: None }, &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write))),
        // Semantic range violation: caller-supplied now is too far in the future.
        // Raise -32602 so the destructive pruneRecallTraces path is never reached.
        Err(V2DreamError::InvalidArgument(message)) => {
            use crate::v2::codec::V2InvalidArgument;
            Err(V2InvalidArgument::new("now", message)
                .correction("Provide a 'now' no more than 24 hours in the future.")
                .into_jsonrpc_error())
        }
    }
}
