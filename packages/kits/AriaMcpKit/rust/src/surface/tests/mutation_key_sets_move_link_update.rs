// codechi:test rit
//! Schema key-set parity gates for move, link and update. Each gate checks the contract's reply
//! shape and its advertised schema; link lifecycle is optional, so its emitted keys need only be
//! a subset.

use crate::surface::*;
use super::support::*;

/// Gate: moot_move_memory data is empty.
#[test]
fn mutation_response_key_set_move_matches_declared_schema() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2MoveMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id: String = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("move key-set gate", CaptureChannel::Typed, "default", LatticeAnchor::udc("000"), "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };

    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Move(V2MoveMemoryRequest {
            memory_id: drawer_uuid,
            wing: "test-wing".to_owned(),
            room: "test-room".to_owned(),
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 100,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("move must succeed");

    assert_eq!(response["structuredContent"]["data"], serde_json::json!({}));
    let surface = SelectedSurface::selected(false, true);
    let declared_keys: std::collections::BTreeSet<String> = surface
        .catalog()
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "moot_move_memory")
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
        "moot_move_memory data key set must equal the declared schema properties — \
         got extras {:?} and missing {:?}",
        actual_keys.difference(&declared_keys).collect::<std::collections::BTreeSet<_>>(),
        declared_keys.difference(&actual_keys).collect::<std::collections::BTreeSet<_>>(),
    );
}

/// A moot_link_memories success reply's data follows the `proposed`
/// argument: with `proposed` omitted it is exactly `{tunnel_id,
/// lifecycle: "active"}` (the lifecycle the server defaulted), and with
/// `proposed` sent it is exactly `{tunnel_id}`; the tunnel id is always a
/// minted UUID.
#[test]
fn link_reply_keys_follow_proposed_argument() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2LinkMemoriesRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    // (case, whether `proposed: false` is sent, the exact data expected
    // beside the minted tunnel_id)
    let cases = [
        ("proposed omitted", false, json!({"lifecycle": "active"})),
        ("proposed sent", true, json!({})),
    ];
    for (case, proposed_sent, expected) in cases {
        let registry = EstateRegistry::new_inmemory();
        let handle = registry.default.handle.clone();
        // Two drawers in different rooms so the link can resolve node names.
        let (from_id, to_id): (String, String) = {
            let coord = registry.coord.lock().expect("coord lock");
            let d1 = coord.capture(
                &handle,
                CaptureFrame::new("link source", CaptureChannel::Typed, "wing-a", LatticeAnchor::udc("001"), "test", "test-embed-v1"),
                NOW,
            ).expect("capture source");
            let d2 = coord.capture(
                &handle,
                CaptureFrame::new("link target", CaptureChannel::Typed, "wing-b", LatticeAnchor::udc("002"), "test", "test-embed-v1"),
                NOW + 1,
            ).expect("capture target");
            (d1.id.clone(), d2.id.clone())
        };
        let mut arguments = json!({"from_id": from_id, "to_id": to_id, "relationship": "supports"});
        if proposed_sent {
            arguments["proposed"] = json!(false);
        }
        let response = run_memory_mutation(
            MemoryMutationRequest::Link(V2LinkMemoriesRequest {
                from_id: Uuid::parse_str(&from_id).expect("from uuid"),
                to_id: Uuid::parse_str(&to_id).expect("to uuid"),
                relationship: "supports".to_owned(),
                confidence: None,
                evidence: None,
                proposed: false,
                estate_id: None,
            }),
            &arguments,
            &registry,
            &V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write),
            NOW + 100,
            EstatePosture::Live,
            &SurfacedRecallLedger::new(),
            &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
        ).expect("link must succeed");

        let mut data = response["structuredContent"]["data"].clone();
        let tunnel_id = data.as_object_mut().expect("data object").remove("tunnel_id");
        assert!(tunnel_id.as_ref().and_then(|id| id.as_str()).is_some_and(|id| Uuid::parse_str(id).is_ok()),
            "{case}: minted tunnel_id; got {response}");
        assert_eq!(data, expected, "{case}: {response}");
    }
}

/// Gate: moot_update_memory data is empty.
#[test]
fn mutation_response_key_set_update_matches_declared_schema() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{V2UpdateMemoryRequest, V2UpdateMutation};
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let drawer_id: String = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("update key-set gate", CaptureChannel::Typed, "default", LatticeAnchor::udc("000"), "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };

    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: drawer_uuid,
            // V2UpdateMutation::Confirm maps to MutationKind::Confirm at the lower layer.
            // Any simple (no-payload) variant works here; the key-set check is on the
            // response shape, not on the semantic outcome.
            mutation: V2UpdateMutation::Confirm,
            note: None,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 100,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("update must succeed");

    assert_eq!(response["structuredContent"]["data"], serde_json::json!({}));
    let surface = SelectedSurface::selected(false, true);
    let declared_keys: std::collections::BTreeSet<String> = surface
        .catalog()
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "moot_update_memory")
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
        "moot_update_memory data key set must equal the declared schema properties — \
         got extras {:?} and missing {:?}",
        actual_keys.difference(&declared_keys).collect::<std::collections::BTreeSet<_>>(),
        declared_keys.difference(&actual_keys).collect::<std::collections::BTreeSet<_>>(),
    );
}
