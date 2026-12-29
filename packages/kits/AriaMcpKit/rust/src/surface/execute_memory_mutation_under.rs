//! `execute_memory_mutation_under`: one typed memory mutation under an
//! explicit sensitivity ceiling.
//!
//! Past 150 lines: one function whose mutation dispatch, dereference write
//! and refusal mapping share one request, tool and result; splitting it would
//! add structure those steps do not need. The success reply is built in
//! `memory_mutation_reply`.

use super::*;

/// [`run_memory_mutation`] under an explicit sensitivity ceiling instead
/// of a live grant ledger: a row above `maximum_sensitivity` is not found.
/// `caller_binding` is the caller the mutation runs as, chosen by the entry
/// point for this operation: the public lane passes a caller named by the
/// server identity, which is never the user; production code passes
/// `V2CallerBinding::User` only from the manager lane.
/// `arguments` is the call's argument object, which the success reply's
/// confirmation builder reads to tell an omitted argument from a sent one.
pub(crate) fn execute_memory_mutation_under(
    request: MemoryMutationRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    caller_binding: crate::v2::caller_binding::V2CallerBinding,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
    posture: crate::estate_posture::EstatePosture,
    surfaced_recall_ledger: &crate::surfaced_recall_ledger::SurfacedRecallLedger,
    maximum_sensitivity: locus_kit::adjectives::AdjectiveSensitivity,
) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::memory_mutations::{
        CoordinatorMemoryMutationLower, V2MemoryMutationError, V2MemoryMutationService,
    };
    let service = V2MemoryMutationService::new(
        SelectedMemoryMutationAuthority {
            registry,
            caller_binding: &caller_binding,
            now_millis,
            maximum_sensitivity,
        },
        CoordinatorMemoryMutationLower::new(Arc::clone(&registry.default.coord)),
    );
    // The target id is captured here, before the request is consumed by the
    // match below. Erase is excluded, since the row it destroys is not
    // rewarded; link and review are excluded because they name a tunnel
    // rather than a surfaced memory.
    let dereference_id: Option<Uuid> = match &request {
        MemoryMutationRequest::Update(request) => Some(request.memory_id),
        MemoryMutationRequest::Withdraw(request) => Some(request.memory_id),
        MemoryMutationRequest::Confirm(request) => Some(request.memory_id),
        MemoryMutationRequest::Move(request) => Some(request.memory_id),
        _ => None,
    };
    let (tool, result) = match request {
        MemoryMutationRequest::Update(request) => (
            crate::v2::memory_mutations::UPDATE_MEMORY_TOOL, service.update(request)),
        MemoryMutationRequest::Withdraw(request) => (
            crate::v2::memory_mutations::WITHDRAW_MEMORY_TOOL, service.withdraw(request)),
        MemoryMutationRequest::Erase(request) => (
            crate::v2::memory_mutations::ERASE_MEMORY_TOOL, service.erase(request)),
        MemoryMutationRequest::Confirm(request) => (
            crate::v2::memory_mutations::CONFIRM_MEMORY_TOOL, service.confirm(request)),
        MemoryMutationRequest::Move(request) => (
            crate::v2::memory_mutations::MOVE_MEMORY_TOOL, service.move_memory(request)),
        MemoryMutationRequest::Link(request) => (
            crate::v2::memory_mutations::LINK_MEMORIES_TOOL, service.link(request)),
        MemoryMutationRequest::Review(request) => (
            crate::v2::memory_mutations::REVIEW_TUNNEL_TOOL, service.review(request)),
    };
    // Fire the reward-trace dereference write only after estate admission and
    // sensitivity resolution. NotFound and AdmissionRefused did not clear both
    // gates, and UserOnlyAccept is refused before the memory is resolved, so
    // its id was never checked. Every other outcome (Ok, Unavailable,
    // GateRefused, OutcomeUnverified, UserOnlyConfirm) did: a successful
    // write, a lifecycle-gate or user-only refusal of a readable row, an
    // unrelated write failure, or a write that landed but whose readback
    // failed all preserve the entitlement the caller demonstrated by surfacing
    // the row's id at recall time. UserOnlyActivation arises only on review,
    // which has no dereference id, so it never reaches the write.
    if !matches!(&result, Err(V2MemoryMutationError::NotFound
        | V2MemoryMutationError::AdmissionRefused
        | V2MemoryMutationError::UserOnlyAccept)) {
        if let Some(memory_id) = dereference_id {
            // Every spelling of the id: the two ports write UUID text in
            // different letter cases and mark_recall_used matches trace rows
            // by the stored id.
            for spelling in locus_kit::id_binding::id_spellings(&memory_id) {
                crate::interface_tools::note_usage(
                    &spelling, &registry.default, surfaced_recall_ledger, posture);
            }
        }
    }
    match result {
        Ok(result) => {
            // The tombstone's counts (LOCUSKIT_SPEC § B-8c) ride in the
            // envelope meta, beside the closed `outcome` in data.
            let erase_counts = matches!(result.payload, Some(crate::v2::memory_mutations::V2MutationResponsePayload::Erase))
                .then_some((result.tombstoned_count, result.skipped_above_unlock, result.skipped_not_exportable));
            let reply = memory_mutation_reply::memory_mutation_reply(tool, arguments, &result);
            let mut rendered = crate::v2::render::success(
                tool,
                &reply.data,
                &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write),
                &reply.text,
            ).map_err(jsonrpc_internal)?;
            // moot_erase_memory: meta.tombstonedCount, meta.skippedAboveUnlock
            // and meta.skippedNotExportable are always present on a tombstone
            // reply. The envelope meta schema admits additional properties, as
            // for meta.withheldBySensitivity.
            if let (Some((tombstoned, skipped, not_exportable)), Some(meta_object)) =
                (erase_counts, rendered["structuredContent"]["meta"].as_object_mut())
            {
                meta_object.insert("tombstonedCount".into(), json!(tombstoned));
                meta_object.insert("skippedAboveUnlock".into(), json!(skipped));
                meta_object.insert("skippedNotExportable".into(), json!(not_exportable));
            }
            Ok(rendered)
        }
        Err(error) => {
            let (code, message, retryable): (&str, String, bool) = match &error {
                // A mutation the estate will not apply (a tunnel the caller
                // may not review, an endorsement the lower refused, an absent
                // tunnel) is `mutation_unavailable`. The wording is identical
                // for every cause so none can be oracled.
                V2MemoryMutationError::Unavailable => (
                    "mutation_unavailable", "The requested mutation is unavailable in the selected estate.".to_owned(), false),
                // The lifecycle gate refused the row's current state; the
                // phrase tells the caller what to do instead.
                V2MemoryMutationError::GateRefused(phrase) => ("gate_refused", phrase.clone(), false),
                // Admission refuses only a foreign estate_id (ARIA_MCP_SPEC
                // §7.3), before any target is resolved, so the answer names
                // the estate and nothing about the row.
                V2MemoryMutationError::AdmissionRefused => (
                    "invalid_argument", "The requested estate is not available to this caller.".to_owned(), false),
                V2MemoryMutationError::OutcomeUnverified(_) => (
                    "outcome_unverified", "The mutation may have landed but its outcome could not be revalidated.".to_owned(), false),
                // Absent and above-ceiling rows produce the same refusal so
                // neither can be distinguished by the caller (oracle-closure).
                V2MemoryMutationError::NotFound => (
                    "memory_not_found", "No authorized memory matched the requested reference.".to_owned(), false),
                // S-3 protects the row: a stated reason the
                // caller can act on, naming the owner path.
                V2MemoryMutationError::EverAcceptedRefused => (
                    "gate_refused", crate::interface_tools::EVER_ACCEPTED_ERASE_MESSAGE.to_owned(), false),
                // Swift's wording and code, byte for byte: a bad `decision`
                // for this caller, not an unavailable mutation.
                V2MemoryMutationError::UserOnlyActivation => (
                    "invalid_argument",
                    crate::v2::user_only_refusal::USER_ONLY_ACTIVATION_MESSAGE.to_owned(),
                    false),
                V2MemoryMutationError::UserOnlyAccept => (
                    "invalid_argument",
                    crate::v2::memory_user_only_gate::USER_ONLY_ACCEPT_MESSAGE.to_owned(),
                    false),
                V2MemoryMutationError::UserOnlyConfirm => (
                    "invalid_argument",
                    crate::v2::memory_user_only_gate::USER_ONLY_CONFIRM_MESSAGE.to_owned(),
                    false),
            };
            let mut rendered = crate::v2::render::refusal(
                tool,
                &crate::v2::render::V2OperationalRefusal {
                    code: code.to_owned(), message, retryable, recovery: None,
                },
                &packet_meta(meta, crate::v2::operation::V2OperationEffect::Write),
            );
            // A user-only refusal names the argument at fault, as a malformed
            // argument's data does (ARIA_MCP_SPEC §7.3).
            if let (Some(argument), Some(error_object)) = (
                crate::v2::user_only_refusal::user_only_refusal(&error, tool),
                rendered["structuredContent"]["error"].as_object_mut(),
            ) {
                error_object.insert("data".into(), argument.data());
            }
            Ok(rendered)
        }
    }
}
