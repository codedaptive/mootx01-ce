// codechi:test zit
//! `coaching_hint` on erase, migration confirm, link and the recall lenses.
use std::collections::BTreeMap;

use serde_json::json;
use uuid::Uuid;

use crate::surface::{MemoryMutationRequest, SurfaceRequest};
use crate::v2::memory_mutations::{V2EraseMemoryRequest, V2LinkMemoriesRequest};
use crate::v2::orchestration::V2ConfirmMigrationRequest;
use crate::v2::recall_lens::{V2RecallLensOperation, V2RecallLensRequest};

use super::coaching_hint;
use super::test_support::{empty_results_result, success_result};

// -----------------------------------------------------------------------
// moot_erase_memory — confirmation:false trigger
//
// In the v2 dispatcher the decoder rejects confirmation:false before reaching
// this path. The check is present for spec completeness; this unit test
// exercises it directly.
// -----------------------------------------------------------------------

#[test]
fn erase_memory_confirmation_false_triggers_hint() {
    let request = SurfaceRequest::MemoryMutation(MemoryMutationRequest::Erase(
        V2EraseMemoryRequest {
            memory_id: Uuid::nil(),
            confirmation: false, // decoder blocks this in practice; spec-completeness path
            reason: None,
            estate_id: None,
        },
    ));
    let result = success_result("hypothetical success");
    let hint = coaching_hint(&request, &result)
        .expect("confirmation:false must produce a hint");
    assert!(
        hint.contains("confirmation") && hint.contains("true"),
        "erase hint must explain the confirmation requirement; got: {hint:?}"
    );
}

#[test]
fn erase_memory_confirmation_true_no_hint() {
    let request = SurfaceRequest::MemoryMutation(MemoryMutationRequest::Erase(
        V2EraseMemoryRequest {
            memory_id: Uuid::nil(),
            confirmation: true,
            reason: None,
            estate_id: None,
        },
    ));
    let result = success_result("erased");
    assert!(
        coaching_hint(&request, &result).is_none(),
        "confirmation:true must NOT produce a hint"
    );
}

// -----------------------------------------------------------------------
// moot_migration_confirm — disqualified trigger
// -----------------------------------------------------------------------

#[test]
fn migration_confirm_disqualified_text_triggers_hint() {
    let id = Uuid::nil();
    let request = SurfaceRequest::MigrationConfirm(V2ConfirmMigrationRequest {
        winner_branch_id: Some(id),
        discard_branch_ids: vec![],
        estate_id: None,
    });
    // Synthetic result containing "disqualified" in the text.
    let result = json!({
        "content": [{ "type": "text", "text": "one branch was disqualified during the migration" }],
        "structuredContent": { "data": {}, "meta": {} },
        "isError": false
    });
    let hint = coaching_hint(&request, &result)
        .expect("disqualified text must trigger a hint");
    assert!(
        hint.contains("disqualified") || hint.contains("moot_estate_status"),
        "migration hint must mention disqualified branches or estate status; got: {hint:?}"
    );
}

#[test]
fn migration_confirm_disqualified_structured_content_triggers_hint() {
    let id = Uuid::nil();
    let request = SurfaceRequest::MigrationConfirm(V2ConfirmMigrationRequest {
        winner_branch_id: Some(id),
        discard_branch_ids: vec![],
        estate_id: None,
    });
    // Synthetic result with non-empty disqualified array in structuredContent.
    let result = json!({
        "content": [{ "type": "text", "text": "migration result" }],
        "structuredContent": { "data": { "disqualified": [{ "id": "some-branch" }] }, "meta": {} },
        "isError": false
    });
    let hint = coaching_hint(&request, &result)
        .expect("disqualified array in structuredContent must trigger a hint");
    assert!(
        hint.contains("disqualified") || hint.contains("moot_estate_status"),
        "migration hint must mention disqualified branches or estate status; got: {hint:?}"
    );
}

// -----------------------------------------------------------------------
// moot_link_memories — unresolved-IDs trigger
//
// The v2 dispatcher returns a refusal (isError:true) when memory IDs cannot
// be resolved via the lower adapter. The hint checks text content; this unit
// test exercises that path directly with a synthetic success result.
// -----------------------------------------------------------------------

#[test]
fn link_memories_unresolved_text_triggers_hint() {
    let from_id = Uuid::new_v4();
    let to_id = Uuid::new_v4();
    let request = SurfaceRequest::MemoryMutation(MemoryMutationRequest::Link(
        V2LinkMemoriesRequest {
            from_id,
            to_id,
            relationship: "relates".to_owned(),
            confidence: None,
            evidence: None,
            proposed: false,
            estate_id: None,
        },
    ));
    let result = json!({
        "content": [{ "type": "text", "text": "unresolved: one or more memory IDs could not be found" }],
        "structuredContent": { "data": {}, "meta": {} },
        "isError": false
    });
    let hint = coaching_hint(&request, &result)
        .expect("unresolved text must trigger a hint for moot_link_memories");
    assert!(
        hint.contains("IDs") || hint.contains("moot_memory_search"),
        "link hint must mention IDs or searching; got: {hint:?}"
    );
}

// -----------------------------------------------------------------------
// Any lens — zero-results trigger
// -----------------------------------------------------------------------

#[test]
fn recall_lens_zero_results_triggers_hint() {
    let request = SurfaceRequest::Recall(V2RecallLensRequest {
        operation: V2RecallLensOperation::RecallPrecise,
        estate_id: None,
        values: BTreeMap::new(),
    });
    let result = empty_results_result();
    let hint = coaching_hint(&request, &result)
        .expect("lens zero-results must produce a hint");
    assert!(
        hint.contains("zero results") || hint.contains("moot_list_lenses"),
        "lens hint must mention zero results or moot_list_lenses; got: {hint:?}"
    );
}
