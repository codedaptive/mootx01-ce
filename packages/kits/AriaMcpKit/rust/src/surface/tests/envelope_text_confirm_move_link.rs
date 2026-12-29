// codechi:test rit
//! `content[0].text` parity gates for confirm, move and link. Each asserts that
//! `content[0].text` is byte-equal to the Swift wire text.

use crate::surface::*;
use super::support::*;

/// Parity gate: moot_confirm_memory content[0].text.
#[test]
fn mutation_envelope_text_confirm() {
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

    let drawer_id = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(&handle, CaptureFrame::new(
            "text-gate-confirm", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        ), NOW).expect("capture").id.clone()
    };
    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Confirm(V2ConfirmMemoryRequest {
            memory_id: drawer_uuid, estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("confirm must succeed");

    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Confirmed memory.",
        "content[0].text must match Swift (moot_confirm_memory); got {:?}",
        response["content"][0]["text"]
    );
}

/// Parity gate: moot_move_memory content[0].text.
#[test]
fn mutation_envelope_text_move() {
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

    let drawer_id = {
        let coord = registry.coord.lock().expect("coord lock");
        coord.capture(&handle, CaptureFrame::new(
            "text-gate-move", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("000"), "test", "test-embed-v1",
        ), NOW).expect("capture").id.clone()
    };
    let drawer_uuid = Uuid::parse_str(&drawer_id).expect("uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Move(V2MoveMemoryRequest {
            memory_id: drawer_uuid,
            wing: "Archive".to_owned(),
            room: "Moved".to_owned(),
            estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("move must succeed");

    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        "Moved memory.",
        "content[0].text must match Swift (moot_move_memory); got {:?}",
        response["content"][0]["text"]
    );
}

/// Parity gate: moot_link_memories content[0].text, active (lifecycle=active) path.
#[test]
fn mutation_envelope_text_link_active() {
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
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let (from_id, to_id) = {
        let coord = registry.coord.lock().expect("coord lock");
        let f = coord.capture(&handle, CaptureFrame::new(
            "text-gate-link-a-from", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("la-f"), "test", "test-embed-v1",
        ), NOW).expect("capture from").id.clone();
        let t = coord.capture(&handle, CaptureFrame::new(
            "text-gate-link-a-to", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("la-t"), "test", "test-embed-v1",
        ), NOW + 1).expect("capture to").id.clone();
        (Uuid::parse_str(&f).expect("from uuid"), Uuid::parse_str(&t).expect("to uuid"))
    };
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id, to_id, relationship: "relates".to_owned(),
            confidence: None, evidence: None, proposed: false, estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("link must succeed");

    let tunnel_id = response["structuredContent"]["data"]["tunnel_id"].as_str().expect("minted tunnel id");
    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        format!("Linked memories with tunnel {tunnel_id}."),
        "content[0].text must match Swift (moot_link_memories active); got {:?}",
        response["content"][0]["text"]
    );
}

/// Parity gate: moot_link_memories content[0].text, proposed path.
#[test]
fn mutation_envelope_text_link_proposed() {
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
    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let (from_id, to_id) = {
        let coord = registry.coord.lock().expect("coord lock");
        let f = coord.capture(&handle, CaptureFrame::new(
            "text-gate-link-p-from", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("lp-f"), "test", "test-embed-v1",
        ), NOW).expect("capture from").id.clone();
        let t = coord.capture(&handle, CaptureFrame::new(
            "text-gate-link-p-to", CaptureChannel::Typed, "default",
            LatticeAnchor::udc("lp-t"), "test", "test-embed-v1",
        ), NOW + 1).expect("capture to").id.clone();
        (Uuid::parse_str(&f).expect("from uuid"), Uuid::parse_str(&t).expect("to uuid"))
    };
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id, to_id, relationship: "relates".to_owned(),
            confidence: None, evidence: None, proposed: true, estate_id: None,
        }),
        &registry, &meta, NOW + 100, EstatePosture::Live,
        &ledger, &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("proposed link must succeed");

    let tunnel_id = response["structuredContent"]["data"]["tunnel_id"].as_str().expect("minted tunnel id");
    assert_eq!(
        response["content"][0]["text"].as_str().unwrap_or(""),
        format!("Proposed tunnel {tunnel_id}; review it with moot_review_tunnel."),
        "content[0].text must match Swift (moot_link_memories proposed); got {:?}",
        response["content"][0]["text"]
    );
}
