// codechi:test rit
//! Unit test that a reject from a caller that is not the user routes to `object_to_tunnel`.

use crate::surface::*;
use super::support::*;

/// Gate: `moot_review_tunnel` reject from a caller that is not the user routes to
/// the model-objection branch (`object_to_tunnel`) rather than the user-verdict
/// branch (`settle_tunnel`).
///
/// When a standing model endorsement exists, `object_to_tunnel` returns
/// `withdrawn=false, contested=true` — keeping the tunnel proposed so a human
/// sees the dispute, rather than withdrawing it permanently as the user branch
/// would.  This test creates that scenario: model-1 endorses first, then
/// model-2 objects; since model-1's endorsement stands, the tunnel is not
/// withdrawn.
///
/// Entry point: run_memory_mutation → V2MemoryMutationService → lower.review.
///
/// The lower's `!reviewer.is_user()` guard routes the public lane's named
/// callers to object_to_tunnel, which preserves standing endorsements and
/// marks the tunnel contested.
#[test]
fn model_reject_routes_to_object_to_tunnel() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{V2LinkMemoriesRequest, V2ReviewTunnelRequest, V2TunnelDecision};
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let (from_id, to_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        let f = coord.capture(
            &handle,
            CaptureFrame::new(
                "model-reject source",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("mr-f"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture from");

        let t = coord.capture(
            &handle,
            CaptureFrame::new(
                "model-reject target",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("mr-t"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture to");

        (
            Uuid::parse_str(&f.id).expect("parse from uuid"),
            Uuid::parse_str(&t.id).expect("parse to uuid"),
        )
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    // File proposed link.
    let link_response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id,
            to_id,
            relationship: "relates".to_string(),
            confidence: None,
            evidence: None,
            proposed: true,
            estate_id: None,
        }),
        &registry, &meta, NOW + 2,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("link must not error at transport layer");
    assert_eq!(link_response["isError"], false,
        "proposed link must succeed; got: {link_response}");

    let tunnel_id_str = link_response["structuredContent"]["data"]["tunnel_id"]
        .as_str()
        .expect("link response must carry tunnel_id")
        .to_owned();
    let tunnel_id = Uuid::parse_str(&tunnel_id_str).expect("parse tunnel_id");

    // model-1 endorses the proposed tunnel. This creates a standing endorsement
    // that object_to_tunnel will see when model-2 objects.
    let endorse = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id,
            decision: V2TunnelDecision::Endorse,
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 3,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("endorse must not error at transport layer");
    assert_eq!(endorse["isError"], false,
        "model-1 endorse must succeed; got: {endorse}");

    // model-2 objects (a reject from a caller that is not the user) → model-objection branch.
    // model-1's endorsement stands, so object_to_tunnel marks contested rather
    // than withdrawing permanently.
    let reject = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id,
            decision: V2TunnelDecision::Reject,
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 4,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("model reject must not error at transport layer");
    assert_eq!(reject["isError"], false,
        "model reject must succeed (not refuse); got: {reject}");

    // object_to_tunnel with standing model-1 endorsement → withdrawn=false, contested=true.
    // respond_to_tunnel (the neutered path) would return withdrawn=true, contested=false.
    assert_eq!(
        reject["structuredContent"]["data"]["withdrawn"], serde_json::json!(false),
        "model_reject_routes_to_object_to_tunnel: withdrawn must be false when a \
         model endorsement stands; got: {:?}",
        reject["structuredContent"]["data"]["withdrawn"]
    );
    assert_eq!(
        reject["structuredContent"]["data"]["contested"], serde_json::json!(true),
        "model_reject_routes_to_object_to_tunnel: contested must be true when a \
         model endorsement stands; got: {:?}",
        reject["structuredContent"]["data"]["contested"]
    );
}
