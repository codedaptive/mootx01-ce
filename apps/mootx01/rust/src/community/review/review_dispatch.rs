//! `review_dispatch`: the six review tools' routes for `CommunityDispatch`,
//! their argument parsing and the answers given without a review coordinator.

use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use serde_json::{Map, Value};

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use crate::community::contract::{invalid_params, mcp_envelope, validate_empty};
use crate::community::known_fields::known_fields;
use crate::community::wire_uuids::wire_uuids;
use crate::review::ReviewKind;

/// Runs one review tool. Argument errors are `INVALID_PARAMS` and are raised
/// before `review` is consulted; a name outside the six is `METHOD_NOT_FOUND`.
pub(crate) fn review_dispatch(
    review: Option<&CommunityReviewCoordinator>,
    name: &str,
    arguments: &Value,
    unlock: &CommunityReviewUnlock,
) -> Result<Value, JSONRPCError> {
    match name {
        "moot_community_review_dashboard" => {
            validate_empty(arguments, name)?;
            Ok(review_or_unavailable(review, true, |review| review.dashboard(unlock)))
        }
        "moot_community_review_session" => {
            let kind = review_kind(arguments, name)?;
            Ok(review_or_unavailable(review, true, |review| review.review_session(kind, unlock)))
        }
        "moot_community_review_apply" => {
            let [action_id, session_id] = wire_uuids(arguments, name, ["actionID", "sessionID"])?;
            Ok(review_or_unavailable(review, false, |review| review.apply_action(action_id, session_id, unlock)))
        }
        "moot_community_review_reverse" => {
            let [action_id, session_id] = wire_uuids(arguments, name, ["actionID", "sessionID"])?;
            Ok(review_or_unavailable(review, false, |review| review.reverse_action(action_id, session_id, unlock)))
        }
        "moot_community_review_resolve_duplicate" => {
            let [group_id, choice_id, session_id] = wire_uuids(arguments, name, ["groupID", "choiceID", "sessionID"])?;
            Ok(review_or_unavailable(review, false, |review| {
                review.resolve_duplicate(group_id, choice_id, session_id, unlock)
            }))
        }
        "moot_community_review_complete" => {
            let [session_id] = wire_uuids(arguments, name, ["sessionID"])?;
            Ok(review_or_unavailable(review, false, |review| review.complete_session(session_id, unlock)))
        }
        _ => Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}"))),
    }
}

/// Without a review coordinator, dashboard and session are
/// `blocked{daemon-blocked}` and the four mutations
/// `refused{daemon-blocked}` (`reads` picks which).
fn review_or_unavailable(
    review: Option<&CommunityReviewCoordinator>,
    reads: bool,
    call: impl FnOnce(&CommunityReviewCoordinator) -> Value,
) -> Value {
    match review {
        Some(review) => call(review),
        None => {
            let outcome = if reads { "blocked" } else { "refused" };
            let mut unavailable = Map::new();
            unavailable.insert("outcome".into(), outcome.into());
            unavailable.insert("reason".into(), "daemon-blocked".into());
            mcp_envelope(unavailable)
        }
    }
}

/// The `kind` of a one-field argument object.
fn review_kind(arguments: &Value, tool: &str) -> Result<ReviewKind, JSONRPCError> {
    known_fields(arguments, tool, &["kind"])?
        .get("kind")
        .and_then(Value::as_str)
        .and_then(ReviewKind::from_str)
        .ok_or_else(|| invalid_params(format!("{tool}: 'kind' must be one of: morning, endOfDay, weekly")))
}

#[cfg(test)]
#[path = "review_dispatch_tests.rs"]
mod tests;
