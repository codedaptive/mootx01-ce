//! Execution of one admitted provider call. Twin of Swift
//! `FirstPartyProviderExecutor.dispatchFirstPartyProviderTool`: the same
//! checks in the same order, then the operation, then the refusal meta.

use std::sync::Arc;

use genius_locus_kit::EstateMountState;
use serde_json::{json, Map, Value};
use uuid::Uuid;

use crate::community_handler::FirstPartyRecallPolicy;
use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use crate::v2::operation::V2OperationEffect;
use crate::v2::render::V2ResultMeta;

use super::arguments_not_an_object::arguments_not_an_object;
use super::call::Call;
use super::refusal::refusal;
use super::session::Session;
use super::{capability_digest, catalog, operations, validate_arguments, ProviderHost, CONTRACT_VERSION};

/// Tools a restrictive recall policy refuses outright, beside the user's
/// decisions (`operations::is_user_decision`). The reads: their lower paths
/// cannot prove both policy axes, and a redacted answer would still tell the
/// caller that a filtered row exists. The fact writes (`moot_file_fact`,
/// `moot_retire_fact`, `moot_review_fact`) are refused under the same
/// restrictive policy.
const RESTRICTED_TOOLS: [&str; 17] = [
    "moot_memory_list", "moot_fact_search", "moot_read_journal",
    "moot_list_lenses", "moot_lens_keystones", "moot_lens_theme_weather",
    "moot_lens_cohesion", "moot_lens_contradiction", "moot_lens_drift",
    "moot_estate_status", "moot_drain_status", "moot_rebuild_status", "moot_timing_report",
    "moot_file_fact", "moot_retire_fact",
    "moot_review_fact", "moot_connection_proposals",
];

/// Execute one provider call for session `session_id` under `policy`. A name
/// outside the catalog, non-object arguments and a grammar refusal are
/// JSON-RPC errors; everything after them answers with a v2 envelope: the
/// frozen refusal, then the estate, session and policy checks (`admit`), then
/// the operation.
pub(crate) fn execute(
    host: &ProviderHost<'_>,
    name: &str,
    arguments: &Value,
    session_id: Uuid,
    policy: FirstPartyRecallPolicy,
) -> Result<Value, JSONRPCError> {
    let descriptor = catalog::descriptor(name).ok_or_else(|| {
        JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}"))
    })?;
    let arguments = arguments.as_object().ok_or_else(arguments_not_an_object)?;
    validate_arguments(name, arguments, *CONTRACT_VERSION)?;
    let meta = V2ResultMeta::incomplete(*CONTRACT_VERSION, capability_digest(), descriptor.effect);
    if let Some(frozen) = host.posture.frozen_refusal(name) {
        let refused = crate::v2::render::refusal(name, &frozen, &meta);
        return Ok(with_provider_meta(refused, &descriptor.public_name, descriptor.effect));
    }
    // Per-call modifier state starts empty, as on the open lane.
    let _withheld_call = crate::v2::report_withheld::CallGuard::new();
    let _chest_diversity_call = crate::v2::chest_diversity::CallGuard::new();
    let _event_window_call = crate::v2::event_window::CallGuard::new();
    let result = match admit(host, name, arguments, session_id, policy, &meta) {
        Err(refused) => refused,
        Ok(session) => {
            let call = Call { host, session: &session, name, policy, now_millis: crate::dispatch::bench_clock_now(), meta };
            // A lower failure leaves as `operation_failed` with its message.
            operations::run(&call, arguments.clone())
                .unwrap_or_else(|message| call.refusal("operation_failed", &message))
        }
    };
    Ok(with_provider_meta(result, &descriptor.public_name, descriptor.effect))
}

/// The estate and session checks, then the restrictive-policy gate.
fn admit(
    host: &ProviderHost<'_>,
    name: &str,
    arguments: &Map<String, Value>,
    session_id: Uuid,
    policy: FirstPartyRecallPolicy,
    meta: &V2ResultMeta,
) -> Result<Arc<Session>, Value> {
    let estate = &host.registry.default;
    let mounted = estate.coord.lock()
        .is_ok_and(|coordinator| coordinator.mount_state(&estate.handle) == Some(EstateMountState::Mounted));
    if !mounted {
        return Err(refusal(name, meta, "estate_unavailable", "The selected estate is not available to this caller."));
    }
    // The selected estate's identity is its handle's, as on every v2 path.
    let session = host.sessions.admit(session_id, Uuid::from_bytes(estate.handle.estate_uuid)).ok_or_else(|| {
        refusal(name, meta, "caller_mismatch", "The authenticated caller context no longer matches this session.")
    })?;
    if policy != FirstPartyRecallPolicy::NO_GRANT && (RESTRICTED_TOOLS.contains(&name) || operations::is_user_decision(name, arguments)) {
        return Err(refusal(name, meta, "recall_policy_restricted", "The active recall policy does not permit this operation."));
    }
    Ok(session)
}

/// Every refusal leaves with exactly the provider's meta: its contract
/// version, its digest, the catalog effect and `incomplete`, the identity its
/// clients pin. A success keeps the meta its operation produced, without the
/// build id and digest, except `moot_list_lenses`, which reports the
/// provider's.
fn with_provider_meta(mut result: Value, name: &str, effect: V2OperationEffect) -> Value {
    let refused = result["isError"] == Value::Bool(true);
    let Some(structured) = result.get_mut("structuredContent").and_then(Value::as_object_mut) else {
        return result;
    };
    if refused {
        if structured.contains_key("error") {
            structured.insert("meta".to_owned(), json!({
                "build_id": *CONTRACT_VERSION,
                "capability_digest": capability_digest(),
                "effect": effect,
                "completeness": "incomplete",
            }));
        }
    } else if name != crate::v2::cognition_catalog::LIST_LENSES_TOOL {
        if let Some(meta) = structured.get_mut("meta").and_then(Value::as_object_mut) {
            meta.remove("build_id");
            meta.remove("capability_digest");
        }
    }
    result
}
