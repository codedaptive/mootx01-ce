// codechi:test rit
//! `content[0].text` parity gates for review decisions. Each asserts that `content[0].text`
//! is byte-equal to the Swift wire text.

use crate::surface::*;
use super::support::*;

/// Parity gate: moot_review_tunnel content[0].text, endorse path.
#[test]
fn mutation_envelope_text_review_endorse() {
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
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    let (from_id, to_id) = {
        let coord = registry.coord.lock().expect("coord lock");
        let f = coord.capture(&handle, CaptureFrame::new(
            "text-gate-endorse-from", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("end-f"), "test", "test-embed-v1",
        ), NOW).expect("from").id.clone();
        let t = coord.capture(&handle, CaptureFrame::new(
            "text-gate-endorse-to", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("end-t"), "test", "test-embed-v1",
        ), NOW + 1).expect("to").id.clone();
        (Uuid::parse_str(&f).expect("from uuid"), Uuid::parse_str(&t).expect("to uuid"))
    };

    // File proposed link and extract the tunnel_id.
    let link_response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id, to_id, relationship: "relates".to_owned(),
            confidence: None, evidence: None, proposed: true, estate_id: None,
        }),
        &registry, &meta, NOW + 2, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("link must succeed");
    let tunnel_id_str = link_response["structuredContent"]["data"]["tunnel_id"]
        .as_str().expect("tunnel_id in link response").to_owned();
    let tunnel_id = Uuid::parse_str(&tunnel_id_str).expect("parse tunnel_id");

    let endorse = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id, decision: V2TunnelDecision::Endorse, note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 3, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("endorse must succeed");

    assert_eq!(
        endorse["content"][0]["text"].as_str().unwrap_or(""),
        "Endorsed tunnel.",
        "content[0].text must match Swift (moot_review_tunnel endorse); got {:?}",
        endorse["content"][0]["text"]
    );
}

/// Parity gate: moot_review_tunnel content[0].text, model-objection path.
///
/// Guards against the generic literal being restored for this arm.
#[test]
fn mutation_envelope_text_review_objection() {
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
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    let (from_id, to_id) = {
        let coord = registry.coord.lock().expect("coord lock");
        let f = coord.capture(&handle, CaptureFrame::new(
            "text-gate-objection-from", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("obj-f"), "test", "test-embed-v1",
        ), NOW).expect("from").id.clone();
        let t = coord.capture(&handle, CaptureFrame::new(
            "text-gate-objection-to", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("obj-t"), "test", "test-embed-v1",
        ), NOW + 1).expect("to").id.clone();
        (Uuid::parse_str(&f).expect("from uuid"), Uuid::parse_str(&t).expect("to uuid"))
    };

    let link_response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id, to_id, relationship: "contradicts".to_owned(),
            confidence: None, evidence: None, proposed: true, estate_id: None,
        }),
        &registry, &meta, NOW + 2, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("link must succeed");
    let tunnel_id_str = link_response["structuredContent"]["data"]["tunnel_id"]
        .as_str().expect("tunnel_id in link response").to_owned();
    let tunnel_id = Uuid::parse_str(&tunnel_id_str).expect("parse tunnel_id");

    // Model-1 endorses so the objection below yields contested=true (not withdrawn).
    run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id, decision: V2TunnelDecision::Endorse, note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 3, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("endorse must succeed");

    // Model-2 objects and the reply describes the objection.
    let objection = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id, decision: V2TunnelDecision::Reject, note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 4, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("model objection must succeed");

    assert_eq!(
        objection["content"][0]["text"].as_str().unwrap_or(""),
        "Recorded an objection to the tunnel.",
        "content[0].text must match Swift (moot_review_tunnel objection); got {:?}",
        objection["content"][0]["text"]
    );
}

/// Parity gate: moot_review_tunnel content[0].text, user-settle path.
#[test]
fn mutation_envelope_text_review_settled() {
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
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    let (from_id, to_id) = {
        let coord = registry.coord.lock().expect("coord lock");
        let f = coord.capture(&handle, CaptureFrame::new(
            "text-gate-settle-from", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("set-f"), "test", "test-embed-v1",
        ), NOW).expect("from").id.clone();
        let t = coord.capture(&handle, CaptureFrame::new(
            "text-gate-settle-to", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("set-t"), "test", "test-embed-v1",
        ), NOW + 1).expect("to").id.clone();
        (Uuid::parse_str(&f).expect("from uuid"), Uuid::parse_str(&t).expect("to uuid"))
    };

    let link_response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id, to_id, relationship: "supports".to_owned(),
            confidence: None, evidence: None, proposed: true, estate_id: None,
        }),
        &registry, &meta, NOW + 2, EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("link must succeed");
    let tunnel_id_str = link_response["structuredContent"]["data"]["tunnel_id"]
        .as_str().expect("tunnel_id in link response").to_owned();
    let tunnel_id = Uuid::parse_str(&tunnel_id_str).expect("parse tunnel_id");

    // User accepts and the reply confirms the review.
    let accept = MemoryMutationRequest::Review(V2ReviewTunnelRequest {
        tunnel_id, decision: V2TunnelDecision::Accept, note: None,
        estate_id: None,
    });
    let settle = execute_memory_mutation_under(
        accept.clone(), &wire_arguments(&accept), &registry,
        crate::v2::caller_binding::V2CallerBinding::User(crate::v2::trusted_user::TrustedUser::issue()),
        &meta, NOW + 3, EstatePosture::Live, &ledger,
        locus_kit::adjectives::AdjectiveSensitivity::Elevated,
    ).expect("user accept must succeed");

    assert_eq!(
        settle["content"][0]["text"].as_str().unwrap_or(""),
        "Reviewed tunnel.",
        "content[0].text must match Swift (moot_review_tunnel user settle); got {:?}",
        settle["content"][0]["text"]
    );
}
