// codechi:test rit
//! Schema key-set parity gates for withdraw, erase and confirm.

use crate::surface::*;
use super::support::*;

// ── Schema key-set parity gates ───────────────────────────────────────────
//
// Each gate checks the contract's reply shape and its advertised schema.
// Link lifecycle is optional, so its emitted keys need only be a subset.

/// Gate: moot_withdraw_memory data is empty.
#[test]
fn mutation_response_key_set_withdraw_matches_declared_schema() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2WithdrawMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id: String = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("withdraw key-set gate", CaptureChannel::Typed, "default", LatticeAnchor::udc("000"), "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };

    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Withdraw(V2WithdrawMemoryRequest {
            memory_id: drawer_uuid,
            reason: None,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 100,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("withdraw must succeed");

    assert_eq!(response["structuredContent"]["data"], serde_json::json!({}));
    let surface = SelectedSurface::selected(false, true);
    let declared_keys: std::collections::BTreeSet<String> = surface
        .catalog()
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "moot_withdraw_memory")
        .unwrap()["outputSchema"]["properties"]["data"]["properties"]
        .as_object()
        .expect("data properties must be an object")
        .keys()
        .cloned()
        .collect();

    let actual_keys: std::collections::BTreeSet<String> = response["structuredContent"]["data"]
        .as_object()
        .expect("data must be a JSON object")
        .keys()
        .cloned()
        .collect();

    assert_eq!(
        actual_keys,
        declared_keys,
        "moot_withdraw_memory data key set must equal the declared schema properties — \
         got extras {:?} and missing {:?}",
        actual_keys.difference(&declared_keys).collect::<std::collections::BTreeSet<_>>(),
        declared_keys.difference(&actual_keys).collect::<std::collections::BTreeSet<_>>(),
    );
}

/// Gate: moot_erase_memory data carries exactly
/// { outcome, refused_sibling_memory_ids }.
#[test]
fn mutation_response_key_set_erase_matches_declared_schema() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2EraseMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id: String = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("erase key-set gate", CaptureChannel::Typed, "default", LatticeAnchor::udc("000"), "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };

    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: drawer_uuid,
            confirmation: true,
            reason: None,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 100,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("erase must succeed");

    assert_eq!(response["structuredContent"]["data"], serde_json::json!({"outcome": "tombstoned", "refused_sibling_memory_ids": []}));
    let surface = SelectedSurface::selected(false, true);
    let declared_keys: std::collections::BTreeSet<String> = surface
        .catalog()
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "moot_erase_memory")
        .unwrap()["outputSchema"]["properties"]["data"]["properties"]
        .as_object()
        .expect("data properties must be an object")
        .keys()
        .cloned()
        .collect();

    let actual_keys: std::collections::BTreeSet<String> = response["structuredContent"]["data"]
        .as_object()
        .expect("data must be a JSON object")
        .keys()
        .cloned()
        .collect();

    assert_eq!(
        actual_keys,
        declared_keys,
        "moot_erase_memory data key set must equal the declared schema properties — \
         got extras {:?} and missing {:?}",
        actual_keys.difference(&declared_keys).collect::<std::collections::BTreeSet<_>>(),
        declared_keys.difference(&actual_keys).collect::<std::collections::BTreeSet<_>>(),
    );
}

/// Gate: moot_confirm_memory data is empty.
#[test]
fn mutation_response_key_set_confirm_matches_declared_schema() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2ConfirmMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id: String = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("confirm key-set gate", CaptureChannel::Typed, "default", LatticeAnchor::udc("000"), "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };

    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Confirm(V2ConfirmMemoryRequest {
            memory_id: drawer_uuid,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 100,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("confirm must succeed");

    assert_eq!(response["structuredContent"]["data"], serde_json::json!({}));
    let surface = SelectedSurface::selected(false, true);
    let declared_keys: std::collections::BTreeSet<String> = surface
        .catalog()
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "moot_confirm_memory")
        .unwrap()["outputSchema"]["properties"]["data"]["properties"]
        .as_object()
        .expect("data properties must be an object")
        .keys()
        .cloned()
        .collect();

    let actual_keys: std::collections::BTreeSet<String> = response["structuredContent"]["data"]
        .as_object()
        .expect("data must be a JSON object")
        .keys()
        .cloned()
        .collect();

    assert_eq!(
        actual_keys,
        declared_keys,
        "moot_confirm_memory data key set must equal the declared schema properties — \
         got extras {:?} and missing {:?}",
        actual_keys.difference(&declared_keys).collect::<std::collections::BTreeSet<_>>(),
        declared_keys.difference(&actual_keys).collect::<std::collections::BTreeSet<_>>(),
    );
}
