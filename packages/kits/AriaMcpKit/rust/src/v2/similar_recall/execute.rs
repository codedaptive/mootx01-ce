//! The similar-recall run: estate selection, the typed recipe, and the
//! refusals of a failed run.
use std::collections::HashMap;

use serde_json::Value;

use crate::estate_registry::EstateRegistry;
use serving_lib::JSONRPCError;
use crate::v2::estate_for::estate_for;
use crate::v2::operation::V2OperationEffect;
use crate::v2::render::{refusal, V2OperationalRefusal, V2ResultMeta};

use super::{project_success, V2SimilarRecallRequest, SIMILAR_RECALL_TOOL};

/// Run the typed recipe after selected-surface admission.  The recipe owns
/// lane selection and ordering; this boundary owns estate selection and the
/// public projection only.
pub fn execute(
    request: V2SimilarRecallRequest,
    registry: &EstateRegistry,
    meta: &V2ResultMeta,
    now_millis: i64,
    maximum_sensitivity: locus_kit::adjectives::AdjectiveSensitivity,
) -> Result<Value, JSONRPCError> {
    let meta = V2ResultMeta::incomplete(
        meta.build_id.clone(), meta.capability_digest.clone(), V2OperationEffect::Read,
    );
    let estate = match estate_for(registry, request.estate_id) {
        Ok(estate) => estate,
        Err(refusal_value) => return Ok(refusal(SIMILAR_RECALL_TOOL, &refusal_value, &meta)),
    };
    let coordinator = match estate.coord.lock() {
        Ok(coordinator) => coordinator,
        Err(_) => return Ok(unavailable("estate_unavailable", "The estate coordinator is unavailable.", &meta)),
    };
    // Explicit caller ceiling; the recipe and the withheld
    // count companion share this exact filter,
    // ANDed with the call's start_date / end_date window,
    // applied before the fetch.
    let filter = match crate::v2::event_window::apply(
        locus_kit::filter::Filter::SensitivityAtMost(maximum_sensitivity),
    ) {
        Ok(filter) => filter,
        Err(e) => return Ok(refusal(SIMILAR_RECALL_TOOL, &V2OperationalRefusal {
            code: "invalid_argument".to_owned(), message: e.message, retryable: false, recovery: None,
        }, &meta)),
    };
    // The recipe gets an empty node-name map, so its rows come back with
    // room ""; `room_names::fill_match_rooms` names them after the run.
    let mut output = match cognition_kit::run_similar_recall(
        &coordinator,
        &estate.handle,
        &request.query,
        request.limit,
        filter.clone(),
        now_millis,
        &HashMap::new(),
    ) {
        Ok(output) => output,
        Err(_) => return Ok(lane_unavailable(&meta)),
    };
    if crate::v2::room_names::fill_match_rooms(&coordinator, &estate.handle, &filter, &mut output.matches).is_err() {
        return Ok(lane_unavailable(&meta));
    }

    let mut frame = locus_kit::filter::RecallFrame::new(vec![filter]);
    frame.hydration_level = locus_kit::filter::HydrationLevel::Full;
    frame.limit = Some(50);
    frame.ordering = locus_kit::filter::Ordering::ByEventTimeDesc;
    if crate::v2::report_withheld::recall(&coordinator, &estate.handle, frame, now_millis).is_err() {
        return Ok(lane_unavailable(&meta));
    }

    project_success(output.matches, &meta)
}

fn unavailable(code: &str, message: &str, meta: &V2ResultMeta) -> Value {
    refusal(SIMILAR_RECALL_TOOL, &V2OperationalRefusal {
        code: code.to_owned(), message: message.to_owned(), retryable: true, recovery: None,
    }, meta)
}

/// The refusal for a failed recipe, room-name read or withheld-count read:
/// retryable, naming this operation as the one to call again in
/// `recovery.required_operation`, as the Swift port's thrown-backend refusal does.
fn lane_unavailable(meta: &V2ResultMeta) -> Value {
    refusal(SIMILAR_RECALL_TOOL, &V2OperationalRefusal {
        code: "lane_unavailable".to_owned(),
        message: "The whole-record similarity lane is unavailable for this request.".to_owned(),
        retryable: true,
        recovery: Some(serde_json::json!({"required_operation": SIMILAR_RECALL_TOOL})),
    }, meta)
}
