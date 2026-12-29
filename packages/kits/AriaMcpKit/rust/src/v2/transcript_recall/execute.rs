//! The transcript recall run after admission, with the refusals only it uses.

use std::collections::HashMap;

use serde_json::Value;
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;
use serving_lib::JSONRPCError;
use crate::v2::estate_for::estate_for;
use crate::v2::operation::V2OperationEffect;
use crate::v2::render::{refusal, V2OperationalRefusal, V2ResultMeta};

use super::admit_transcript_matches::admit_transcript_matches;
use super::backend_unavailable::backend_unavailable;
use super::{project_success, V2TranscriptRecallRequest, TRANSCRIPT_RECALL_TOOL};

/// Run the typed recipe after selected-surface admission.  The recipe owns the
/// fixed lower-stage construction; this boundary owns estate selection, the
/// read-under-grant admission and the public projection. `live_grant` is the
/// live grant's sensitivity and id; without one the ceiling is elevated and
/// nothing is audited.
pub fn execute(
    request: V2TranscriptRecallRequest,
    registry: &EstateRegistry,
    meta: &V2ResultMeta,
    now_millis: i64,
    live_grant: Option<(locus_kit::adjectives::AdjectiveSensitivity, Uuid)>,
) -> Result<Value, JSONRPCError> {
    let meta = V2ResultMeta::incomplete(
        meta.build_id.clone(), meta.capability_digest.clone(), V2OperationEffect::Read,
    );
    let estate = match estate_for(registry, request.estate_id) {
        Ok(estate) => estate,
        Err(refusal_value) => return Ok(refusal(TRANSCRIPT_RECALL_TOOL, &refusal_value, &meta)),
    };
    let mut coordinator = match estate.coord.lock() {
        Ok(coordinator) => coordinator,
        Err(_) => return Ok(unavailable("estate_unavailable", "The estate coordinator is unavailable.", &meta)),
    };
    // Explicit caller ceiling. CurrentlyBelieve remains a
    // default predicate; the recipe and count companion share this exact filter,
    // ANDed with the call's start_date / end_date window,
    // applied before the fetch.
    let filter = match crate::v2::event_window::apply(
        locus_kit::filter::Filter::SensitivityAtMost(live_grant.map_or(
            locus_kit::adjectives::AdjectiveSensitivity::Elevated, |(sensitivity, _)| sensitivity,
        )),
    ) {
        Ok(filter) => filter,
        Err(e) => return Ok(refusal(TRANSCRIPT_RECALL_TOOL, &V2OperationalRefusal {
            code: "invalid_argument".to_owned(), message: e.message, retryable: false, recovery: None,
        }, &meta)),
    };
    // The recipe gets an empty node-name map, so its rows come back with
    // room ""; `room_names::fill_match_rooms` names them after the run.
    let mut output = match cognition_kit::run_transcript_recall(
        &coordinator,
        &estate.handle,
        &request.query,
        filter.clone(),
        now_millis,
        &HashMap::new(),
    ) {
        Ok(output) => output,
        Err(_) => return Ok(backend_unavailable(&meta)),
    };

    if !output.strict.available {
        return Ok(unavailable_with_evidence(&output.strict, &meta));
    }
    if let Some((_, grant)) = live_grant {
        admit_transcript_matches(&mut coordinator, estate, &request.query, &filter, now_millis, grant, &mut output);
    }
    if crate::v2::room_names::fill_match_rooms(&coordinator, &estate.handle, &filter, &mut output.matches).is_err() {
        return Ok(backend_unavailable(&meta));
    }

    let mut frame = locus_kit::filter::RecallFrame::new(vec![filter]);
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    frame.limit = Some(50);
    frame.ordering = locus_kit::filter::Ordering::ByEventTimeDesc;
    if crate::v2::report_withheld::recall(&coordinator, &estate.handle, frame, now_millis).is_err() {
        return Ok(backend_unavailable(&meta));
    }

    project_success(output.matches, output.strict, &meta)
}

fn unavailable(code: &str, message: &str, meta: &V2ResultMeta) -> Value {
    refusal(TRANSCRIPT_RECALL_TOOL, &V2OperationalRefusal {
        code: code.to_owned(), message: message.to_owned(), retryable: true, recovery: None,
    }, meta)
}

fn unavailable_with_evidence(
    evidence: &genius_locus_kit::cross_encoder_stage::StrictTranscriptEvidence,
    meta: &V2ResultMeta,
) -> Value {
    let recovery = serde_json::json!({
        "required_operation": TRANSCRIPT_RECALL_TOOL,
        "strict_rerank": {
            "status": "unavailable",
            "policy_version": "transcript_strict_v1",
            "reason": evidence.reason,
            "encoder_model_id": evidence.active_model_id,
            "encoder_model_version": evidence.active_model_version,
            "query_dimension": evidence.query_dimension,
            "fresh_head_candidates": evidence.fresh_head_candidates,
            "scored_head_candidates": evidence.scored_head_candidates,
            "classifier_profile": evidence.classifier_profile_id,
            "classifier_model_revision": evidence.classifier_model_revision,
            "pool": evidence.validated_pool_limit,
            "head": evidence.validated_head_limit,
            "spans": evidence.validated_spans_limit,
            "rrf_k": evidence.validated_rrf_k,
            "serving_generation": evidence.serving_generation,
            "freshness_verified": evidence.freshness_verified,
        }
    });
    refusal(TRANSCRIPT_RECALL_TOOL, &V2OperationalRefusal {
        code: "rerank_unavailable".to_owned(),
        message: "Strict transcript reranking is unavailable for this request.".to_owned(),
        retryable: true,
        recovery: Some(recovery),
    }, meta)
}
