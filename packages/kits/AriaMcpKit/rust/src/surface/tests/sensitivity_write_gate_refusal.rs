// codechi:test rit
//! Sensitivity write-gate refusals of a Restricted row; the seeding helper is in `support.rs`.

use crate::surface::*;
use super::support::*;

// -----------------------------------------------------------------------
// Sensitivity write-gate tests
//
// These tests drive run_memory_mutation with a real
// SensitivityGrantLedger (empty = ceiling Elevated) against a
// Restricted-sensitivity row.  They are structural: deleting the two
// ceiling-comparison lines in `readable_drawer` (which
// SelectedMemoryMutationAuthority::resolve_memory calls)
// causes every assertion to fail.
// -----------------------------------------------------------------------

/// Gate: every write verb except the tombstone refuses a
/// Restricted-sensitivity row with an empty grant ledger (ceiling
/// Elevated), returning error code
/// `memory_not_found` and message `No authorized memory matched the
/// requested reference.`
#[test]
fn sensitivity_write_gate_refuses_restricted_row_for_each_verb() {
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{
        V2ConfirmMemoryRequest,
        V2MoveMemoryRequest, V2UpdateMemoryRequest, V2UpdateMutation,
        V2WithdrawMemoryRequest,
    };
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let id_str = seed_restricted(&registry, "restricted — gate must refuse all write verbs");
    let uuid = Uuid::parse_str(&id_str).expect("parse uuid");

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    // Empty grant ledger → ceiling = Elevated; Restricted row is above it.
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    struct Verb { name: &'static str, request: MemoryMutationRequest }
    let verbs = vec![
        Verb { name: "update/confirm",
               request: MemoryMutationRequest::Update(V2UpdateMemoryRequest {
                   memory_id: uuid, mutation: V2UpdateMutation::Confirm, note: None, estate_id: None }) },
        Verb { name: "update/correct_sensitivity",
               request: MemoryMutationRequest::Update(V2UpdateMemoryRequest {
                   memory_id: uuid,
                   mutation: V2UpdateMutation::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Normal),
                   note: None, estate_id: None }) },
        Verb { name: "withdraw",
               request: MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
                   memory_id: uuid, reason: None, estate_id: None }) },
        Verb { name: "confirm",
               request: MemoryMutationRequest::Confirm(V2ConfirmMemoryRequest {
                   memory_id: uuid, estate_id: None }) },
        Verb { name: "move",
               request: MemoryMutationRequest::Move(V2MoveMemoryRequest {
                   memory_id: uuid, wing: "w".into(), room: "r".into(), estate_id: None }) },
    ];

    for verb in verbs {
        let response = run_typed_mutation(
            verb.request, &registry, &meta, NOW + 100,
            EstatePosture::Live, &ledger, &grant_ledger,
        ).expect("run_memory_mutation must not return a JSONRPCError");

        assert_eq!(
            response["isError"], true,
            "{}: gate must set isError=true for a Restricted row; got: {}",
            verb.name, response
        );
        assert_eq!(
            response["structuredContent"]["error"]["code"], "memory_not_found",
            "{}: error code must be memory_not_found; got: {}",
            verb.name, response["structuredContent"]["error"]["code"]
        );
        assert_eq!(
            response["structuredContent"]["error"]["message"],
            "No authorized memory matched the requested reference.",
            "{}: error message must be Swift's not-found sentence; got: {}",
            verb.name, response["structuredContent"]["error"]["message"]
        );
    }
}

/// The tombstone (`moot_erase_memory`) of a row above the caller's unlock
/// is skipped and counted, never a not-found refusal (LOCUSKIT_SPEC
/// § B-8c). With an empty grant ledger the unlock is Elevated; the
/// Restricted row survives, the reply is a success with outcome
/// `nothing_tombstoned`, `meta.tombstonedCount == 0` and
/// `meta.skippedAboveUnlock == 1`. A nonexistent id is still
/// `memory_not_found`.
#[test]
fn tombstone_of_a_restricted_row_is_skipped_and_counted_in_meta() {
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2EraseMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;
    let registry = EstateRegistry::new_inmemory();
    let restricted = seed_restricted(&registry, "restricted row above the caller's unlock");
    let restricted_uuid = Uuid::parse_str(&restricted).expect("parse uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: restricted_uuid, confirmation: true, reason: None, estate_id: None }),
        &registry, &meta, NOW + 100, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("run_memory_mutation must not return a JSONRPCError");
    assert_eq!(response["isError"], false, "a skip is not an error: {response}");
    let envelope = &response["structuredContent"];
    assert_eq!(envelope["meta"]["skippedAboveUnlock"], 1, "one record skipped: {envelope}");
    assert_eq!(envelope["meta"]["tombstonedCount"], 0, "zero tombstoned: {envelope}");
    assert_eq!(envelope["meta"]["skippedNotExportable"], 0, "the Rust door is never exportable-only: {envelope}");
    assert_eq!(envelope["data"]["outcome"], "nothing_tombstoned", "a lone skipped target tombstones nothing: {envelope}");
    assert_eq!(envelope["data"]["refused_sibling_memory_ids"], serde_json::json!([]), "a skipped record is never named");
    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Tombstoned nothing for memory; 1 record(s) above the caller's unlock skipped."
    );
    {
        let coord = registry.coord.lock().expect("coord lock");
        let estate = coord.estate_for(&registry.default.handle).expect("estate");
        let row = estate.drawer_by_id(&restricted).expect("read").expect("row survives");
        assert_ne!(row.state(), locus_kit::adjectives::State::Tombstoned, "the row is untouched");
    }

    let absent = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: Uuid::new_v4(), confirmation: true, reason: None, estate_id: None }),
        &registry, &meta, NOW + 100, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("run_memory_mutation must not return a JSONRPCError");
    assert_eq!(absent["structuredContent"]["error"]["code"], "memory_not_found");
}

/// Oracle-closure: the refusal for a Restricted row is byte-equal to the
/// refusal for a freshly generated nonexistent UUID, for each write verb
/// except the tombstone.
#[test]
fn sensitivity_write_gate_refusal_matches_nonexistent_for_each_verb() {
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{
        V2ConfirmMemoryRequest,
        V2MoveMemoryRequest, V2UpdateMemoryRequest, V2UpdateMutation,
        V2WithdrawMemoryRequest,
    };
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let restricted_str = seed_restricted(&registry, "oracle-closure restricted row");
    let restricted_uuid = Uuid::parse_str(&restricted_str).expect("parse restricted uuid");
    let nonexistent_uuid = Uuid::new_v4();

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    // Build both requests for each verb, run them, and compare error objects.
    macro_rules! compare_refusals {
        ($name:expr, $req_restricted:expr, $req_nonexistent:expr) => {{
            let restricted_response = run_typed_mutation(
                $req_restricted, &registry, &meta, NOW + 100,
                EstatePosture::Live, &ledger, &grant_ledger,
            ).expect("restricted execute must not error");
            let nonexistent_response = run_typed_mutation(
                $req_nonexistent, &registry, &meta, NOW + 100,
                EstatePosture::Live, &ledger, &grant_ledger,
            ).expect("nonexistent execute must not error");
            let r_err = &restricted_response["structuredContent"]["error"];
            let n_err = &nonexistent_response["structuredContent"]["error"];
            assert_eq!(
                r_err["code"], n_err["code"],
                "{}: restricted and nonexistent must produce same code", $name
            );
            assert_eq!(
                r_err["message"], n_err["message"],
                "{}: restricted and nonexistent must produce same message", $name
            );
            assert_eq!(
                r_err["retryable"], n_err["retryable"],
                "{}: restricted and nonexistent must produce same retryable", $name
            );
        }};
    }

    compare_refusals!("update/confirm",
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: restricted_uuid, mutation: V2UpdateMutation::Confirm,
            note: None, estate_id: None }),
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: nonexistent_uuid, mutation: V2UpdateMutation::Confirm,
            note: None, estate_id: None }));

    compare_refusals!("update/correct_sensitivity",
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: restricted_uuid,
            mutation: V2UpdateMutation::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Normal),
            note: None, estate_id: None }),
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: nonexistent_uuid,
            mutation: V2UpdateMutation::CorrectSensitivity(locus_kit::adjectives::AdjectiveSensitivity::Normal),
            note: None, estate_id: None }));

    compare_refusals!("withdraw",
        MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
            memory_id: restricted_uuid, reason: None, estate_id: None }),
        MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
            memory_id: nonexistent_uuid, reason: None, estate_id: None }));

    // The tombstone (erase) is not here: a record above the caller's
    // unlock is skipped and counted, never a not-found refusal
    // (LOCUSKIT_SPEC § B-8c). See
    // `tombstone_of_a_restricted_row_is_skipped_and_counted_in_meta`.

    compare_refusals!("confirm",
        MemoryMutationRequest::Confirm(V2ConfirmMemoryRequest {
            memory_id: restricted_uuid, estate_id: None }),
        MemoryMutationRequest::Confirm(V2ConfirmMemoryRequest {
            memory_id: nonexistent_uuid, estate_id: None }));

    compare_refusals!("move",
        MemoryMutationRequest::Move(V2MoveMemoryRequest {
            memory_id: restricted_uuid, wing: "w".into(), room: "r".into(), estate_id: None }),
        MemoryMutationRequest::Move(V2MoveMemoryRequest {
            memory_id: nonexistent_uuid, wing: "w".into(), room: "r".into(), estate_id: None }));
}
