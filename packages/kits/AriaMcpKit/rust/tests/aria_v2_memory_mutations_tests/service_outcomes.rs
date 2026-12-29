// codechi:test rit
use std::sync::Arc;

use serving_lib::JsonValue;
use aria_mcp::v2::memory_mutations::*;

use super::support::{arguments, uuid, Authority, Lower, MEMORY, TUNNEL};

#[test]
fn typed_service_has_stable_operation_identity_and_outcomes() {
    let authority = Authority::default();
    let lower = Lower { refused_ids: vec!["sibling-id-abc".to_owned()], ..Lower::default() };
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(authority, lower);
    let erased = service.erase(V2EraseMemoryRequest {
        memory_id: uuid(MEMORY), confirmation: true, reason: Some("owner-approved".to_owned()), estate_id: None,
    }).unwrap();
    assert_eq!(erased.operation.tool_name(), ERASE_MEMORY_TOOL);
    assert_eq!(erased.outcome, V2MemoryMutationOutcome::TombstonedPartially);
    assert_eq!(erased.memory_id, Some(uuid(MEMORY)));
    assert_eq!(erased.refused_sibling_ids, vec!["sibling-id-abc"]);

    let linked = service.link(V2LinkMemoriesRequest { from_id: uuid(MEMORY), to_id: uuid(TUNNEL), relationship: "contradicts".to_owned(), confidence: None, evidence: None, proposed: false, estate_id: None }).unwrap();
    assert_eq!(linked.operation.tool_name(), LINK_MEMORIES_TOOL);
    assert_eq!(linked.outcome, V2MemoryMutationOutcome::Linked);
    assert_eq!(linked.tunnel_id, Some(uuid(TUNNEL)));
    assert_eq!(*calls.lock().unwrap(), ["erase", "link"]);
}

#[test]
fn endorse_decodes_and_returns_the_typed_review_receipt() {
    let lower = Lower::default();
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(Authority::default(), lower);
    let request = V2ReviewTunnelRequest::decode(&arguments([
        ("tunnel_id", JsonValue::String(TUNNEL.to_owned())),
        ("decision", JsonValue::String("endorse".to_owned())),
    ])).unwrap();
    assert_eq!(request.decision, V2TunnelDecision::Endorse);

    let reviewed = service.review(request).unwrap();
    assert_eq!(reviewed.outcome, V2MemoryMutationOutcome::TunnelEndorsed);
    assert_eq!(reviewed.tunnel_id, Some(uuid(TUNNEL)));
    assert_eq!(reviewed.tunnel_review, Some(V2TunnelReviewReceipt::Endorsed {
        new_endorser: true, distinct_endorsers: 1, contested: false,
    }));
    assert_eq!(*calls.lock().unwrap(), ["review"]);
}

#[test]
fn authenticated_non_user_reviewer_cannot_activate_tunnel() {
    let lower = Lower::default();
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(Authority::default(), lower);
    let request = V2ReviewTunnelRequest::decode(&arguments([
        ("tunnel_id", JsonValue::String(TUNNEL.to_owned())),
        ("decision", JsonValue::String("accept".to_owned())),
    ])).unwrap();

    assert_eq!(service.review(request), Err(V2MemoryMutationError::UserOnlyActivation));
    assert!(calls.lock().unwrap().is_empty(), "non-user accept reached lower review");
}

#[test]
fn erase_confirmation_rejections_do_not_call_lower() {
    let lower = Lower::default();
    let calls = Arc::clone(&lower.calls);
    let _service = V2MemoryMutationService::new(Authority::default(), lower);

    for arguments in [
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("confirmation", JsonValue::Bool(false))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("confirmation", JsonValue::String("no".to_owned()))]),
        arguments([("memory_id", JsonValue::String(MEMORY.to_owned())), ("confirmation", JsonValue::Array(Vec::new()))]),
    ] {
        let error = V2EraseMemoryRequest::decode(&arguments).unwrap_err();
        assert_eq!(error.path, "$.confirmation");
        assert!(calls.lock().unwrap().is_empty(), "invalid confirmation reached lower erase");
    }
}

/// Gate: a partial tombstone (refused siblings present) must produce
/// TombstonedPartially, name the refused ids, and must NOT produce Tombstoned.
#[test]
fn partial_erase_verdict_is_tombstoned_partially_with_refused_ids_lowercase() {
    // Seed a lower that returns one refused sibling id in lowercase form.
    // The service must (a) choose TombstonedPartially when refused_ids is
    // non-empty, and (b) carry the exact refused ids into the result.
    let sibling_id = "a1b2c3d4-e5f6-7890-abcd-ef1234567890";
    let lower = Lower { refused_ids: vec![sibling_id.to_owned()], ..Lower::default() };
    let service = V2MemoryMutationService::new(Authority::default(), lower);

    let result = service.erase(V2EraseMemoryRequest {
        memory_id: uuid(MEMORY), confirmation: true, reason: Some("partial-erase-gate".to_owned()), estate_id: None,
    }).unwrap();

    // Assertion 1: verdict is partial.
    assert_eq!(result.outcome, V2MemoryMutationOutcome::TombstonedPartially,
        "a non-empty refused_ids must produce TombstonedPartially, not {:?}", result.outcome);

    // Assertion 2: refused id is listed and lowercase.
    assert_eq!(result.refused_sibling_ids, vec![sibling_id],
        "refused id must be carried through verbatim");
    assert!(result.refused_sibling_ids.iter().all(|s| s == &s.to_lowercase()),
        "refused ids must be lowercase; got {:?}", result.refused_sibling_ids);

    // Assertion 3 (structural): a full tombstone with no refused ids must NOT
    // produce TombstonedPartially. This isolates the discriminant so the gate
    // cannot pass by accident (e.g. always returning TombstonedPartially).
    let full_lower = Lower::default();
    let full_service = V2MemoryMutationService::new(Authority::default(), full_lower);
    let full_result = full_service.erase(V2EraseMemoryRequest {
        memory_id: uuid(MEMORY), confirmation: true, reason: None, estate_id: None,
    }).unwrap();
    assert_eq!(full_result.outcome, V2MemoryMutationOutcome::Tombstoned,
        "an empty refused_ids must produce Tombstoned, not {:?}", full_result.outcome);
    assert!(full_result.refused_sibling_ids.is_empty(),
        "a full tombstone must carry no refused ids");
}

/// LOCUSKIT_SPEC § B-8c: a record above the caller's unlock
/// is skipped and counted. A target skipped alone tombstones nothing: the
/// outcome is NothingTombstoned (never TombstonedPartially), with the counts
/// in the result and no error. A skipped sibling of a tombstoned target makes
/// the outcome TombstonedPartially.
#[test]
fn a_lone_target_above_the_unlock_is_nothing_tombstoned_with_the_counts() {
    let lower = Lower { skipped: 1, tombstoned: 0, ..Lower::default() };
    let service = V2MemoryMutationService::new(Authority::default(), lower);
    let result = service.erase(V2EraseMemoryRequest {
        memory_id: uuid(MEMORY), confirmation: true, reason: None, estate_id: None,
    }).expect("a skip is not an error");
    assert_eq!(result.outcome, V2MemoryMutationOutcome::NothingTombstoned);
    assert_eq!(result.skipped_above_unlock, 1);
    assert_eq!(result.skipped_not_exportable, 0);
    assert_eq!(result.tombstoned_count, 0);
    assert!(result.refused_sibling_ids.is_empty(), "a skipped record is never named");

    let sibling = V2MemoryMutationService::new(Authority::default(), Lower { skipped: 1, tombstoned: 1, ..Lower::default() })
        .erase(V2EraseMemoryRequest { memory_id: uuid(MEMORY), confirmation: true, reason: None, estate_id: None })
        .unwrap();
    assert_eq!(sibling.outcome, V2MemoryMutationOutcome::TombstonedPartially, "a skipped sibling makes it partial");
    assert_eq!((sibling.tombstoned_count, sibling.skipped_above_unlock), (1, 1));

    let not_public = V2MemoryMutationService::new(Authority::default(), Lower { not_exportable: 1, tombstoned: 1, ..Lower::default() })
        .erase(V2EraseMemoryRequest { memory_id: uuid(MEMORY), confirmation: true, reason: None, estate_id: None })
        .unwrap();
    assert_eq!(not_public.outcome, V2MemoryMutationOutcome::TombstonedPartially, "a sibling skipped as not public makes it partial");
    assert_eq!(not_public.skipped_not_exportable, 1);
}

#[test]
fn revalidation_failure_never_claims_a_confirmed_outcome() {
    let lower = Lower::default();
    let calls = Arc::clone(&lower.calls);
    let service = V2MemoryMutationService::new(Authority { fail_revalidate: true, ..Authority::default() }, lower);
    let result = service.confirm(V2ConfirmMemoryRequest { memory_id: uuid(MEMORY), estate_id: None });
    assert_eq!(result, Err(V2MemoryMutationError::OutcomeUnverified(V2MemoryMutationOperation::ConfirmMemory)));
    assert_eq!(*calls.lock().unwrap(), ["mutate"]);
}

