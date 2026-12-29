//! The success reply of a memory mutation (update, withdraw, erase, confirm,
//! move, link, review_tunnel).

use serde_json::{json, Value};

use crate::v2::memory_mutations::{
    V2MemoryMutationOutcome, V2MemoryMutationResult, V2MutationResponsePayload, V2TunnelReviewReceipt,
    CONFIRM_MEMORY_TOOL, ERASE_MEMORY_TOOL, LINK_MEMORIES_TOOL, MOVE_MEMORY_TOOL, UPDATE_MEMORY_TOOL,
    WITHDRAW_MEMORY_TOOL,
};
use crate::v2::write_confirmation::{V2MemoryMutationConfirmation, V2WriteConfirmation};

/// The reply of `tool`'s mutation: `result` as the lower outcome, projected by
/// its `V2MemoryMutationConfirmation` builder with the call's `arguments`.
pub(super) fn memory_mutation_reply(
    tool: &str,
    arguments: &Value,
    result: &V2MemoryMutationResult,
) -> V2WriteConfirmation {
    let build = match tool {
        UPDATE_MEMORY_TOOL => V2MemoryMutationConfirmation::update,
        WITHDRAW_MEMORY_TOOL => V2MemoryMutationConfirmation::withdraw,
        ERASE_MEMORY_TOOL => V2MemoryMutationConfirmation::erase,
        CONFIRM_MEMORY_TOOL => V2MemoryMutationConfirmation::confirm,
        MOVE_MEMORY_TOOL => V2MemoryMutationConfirmation::move_memory,
        LINK_MEMORIES_TOOL => V2MemoryMutationConfirmation::link,
        _ => V2MemoryMutationConfirmation::review,
    };
    build(arguments, &outcome(result))
}

/// The lower outcome as wire data, in the shape the shared reply vector's
/// `server` uses: the ids and values the lower wrote or decided. A review
/// carries its receipt and, for a settled review, `reviewer` (`agent` for a
/// model's objection, `user` for a user's verdict); an erase carries its
/// outcome, refused siblings and counts.
fn outcome(result: &V2MemoryMutationResult) -> Value {
    let id = |id: Option<uuid::Uuid>| id.map(|id| id.hyphenated().to_string());
    match result.tunnel_review {
        Some(V2TunnelReviewReceipt::Endorsed { new_endorser, distinct_endorsers, contested }) => return json!({
            "tunnel_id": id(result.tunnel_id), "new_endorser": new_endorser,
            "distinct_endorsers": distinct_endorsers, "contested": contested,
        }),
        Some(V2TunnelReviewReceipt::Settled { withdrawn, contested, is_objection }) => return json!({
            "tunnel_id": id(result.tunnel_id), "withdrawn": withdrawn, "contested": contested,
            "reviewer": if is_objection { "agent" } else { "user" },
        }),
        None => {}
    }
    let memory_id = id(result.memory_id);
    match &result.payload {
        Some(V2MutationResponsePayload::Erase) => json!({
            "memory_id": memory_id,
            "outcome": mutation_outcome_wire_value(result.outcome),
            "refused_sibling_memory_ids": result.refused_sibling_ids,
            "skipped": result.skipped_above_unlock,
            "not_exportable": result.skipped_not_exportable,
            "tombstoned": result.tombstoned_count,
        }),
        Some(V2MutationResponsePayload::Confirm) => json!({"memory_id": memory_id, "mutation": "confirm"}),
        Some(V2MutationResponsePayload::Move { wing, room }) =>
            json!({"memory_id": memory_id, "placement": {"wing": wing, "room": room}}),
        Some(V2MutationResponsePayload::Link { from_id, to_id, kind, lifecycle }) => json!({
            "tunnel_id": id(result.tunnel_id), "from_id": from_id.hyphenated().to_string(),
            "to_id": to_id.hyphenated().to_string(), "kind": kind, "lifecycle": lifecycle,
        }),
        Some(V2MutationResponsePayload::Update { mutation }) => json!({"memory_id": memory_id, "mutation": mutation}),
        Some(V2MutationResponsePayload::Withdraw) | None => json!({"memory_id": memory_id}),
    }
}

/// The wire string of a tombstone outcome. The two-word variants are spelled
/// out (`tombstoned_partially`, `nothing_tombstoned`): Debug plus lowercase
/// would drop the separator.
pub(super) fn mutation_outcome_wire_value(outcome: V2MemoryMutationOutcome) -> String {
    match outcome {
        V2MemoryMutationOutcome::TombstonedPartially => "tombstoned_partially".to_owned(),
        V2MemoryMutationOutcome::NothingTombstoned => "nothing_tombstoned".to_owned(),
        other => format!("{other:?}").to_lowercase(),
    }
}
