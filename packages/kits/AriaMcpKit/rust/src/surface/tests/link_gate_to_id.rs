// codechi:test rit
//! Sensitivity write-gate on `moot_link_memories`: a Restricted `to_id` endpoint, its refusal
//! text and the edge it does not write.

use crate::surface::*;
use super::support::*;

/// Gate (a): `moot_link_memories` refuses when the `to_id` endpoint is above the
/// caller's sensitivity ceiling.
///
/// The `from_id` position is already covered by `link_gate_blocks_restricted_from_id`.
/// This test defends the second `resolve_memory(&admitted, request.to_id)?` call in
/// `V2MemoryMutationService::link`. Deleting that line would leave a restricted TARGET
/// linkable, and this test would go red.
///
/// `resolve_memory` returns `NotFound` for .Restricted `to_id`; the service
/// maps that to `isError: true`.
#[test]
fn link_gate_blocks_restricted_to_id() {
    use locus_kit::adjectives::AdjectiveSensitivity;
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

    let (normal_id, restricted_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        let n = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal from_id — within ceiling",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-b-n"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture normal");

        // Seed a .Restricted target — above the default .Elevated ceiling.
        let mut rf = CaptureFrame::new(
            "restricted to_id — link must be blocked",
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("slg-b-r"), "test", "test-embed-v1",
        );
        rf.sensitivity = AdjectiveSensitivity::Restricted;
        let r = coord.capture(&handle, rf, NOW + 1).expect("capture restricted");

        (
            Uuid::parse_str(&n.id).expect("parse normal uuid"),
            Uuid::parse_str(&r.id).expect("parse restricted uuid"),
        )
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    // Ceiling is .Elevated (no grant). The .Restricted to_id must refuse.
    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id: normal_id,
            to_id: restricted_id,
            relationship: "relates".to_string(),
            confidence: None,
            evidence: None,
            proposed: true,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 2,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("execute must not error at the transport layer");

    assert_eq!(
        response["isError"], true,
        "link_gate_blocks_restricted_to_id: expected isError=true for \
         link to a .Restricted to_id; got: {response}"
    );
}

/// Gate (b): the link refusal for a .Restricted `to_id` is byte-equal to the
/// refusal for a freshly generated nonexistent UUID used as `to_id`.
///
/// Oracle-closure: the caller cannot distinguish a restricted row from a missing
/// one by inspecting the error response.
#[test]
fn link_refusal_matches_nonexistent_for_restricted_to_id() {
    use locus_kit::adjectives::AdjectiveSensitivity;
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

    let (normal_id, restricted_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        let n = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal from_id for oracle-closure test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-c-n"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture normal");

        let mut rf = CaptureFrame::new(
            "restricted to_id — oracle-closure",
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("slg-c-r"), "test", "test-embed-v1",
        );
        rf.sensitivity = AdjectiveSensitivity::Restricted;
        let r = coord.capture(&handle, rf, NOW + 1).expect("capture restricted");

        (
            Uuid::parse_str(&n.id).expect("parse normal uuid"),
            Uuid::parse_str(&r.id).expect("parse restricted uuid"),
        )
    };

    let nonexistent_id = Uuid::new_v4();
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    let restricted_response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id: normal_id,
            to_id: restricted_id,
            relationship: "relates".to_string(),
            confidence: None,
            evidence: None,
            proposed: false,
            estate_id: None,
        }),
        &registry, &meta, NOW + 2,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("restricted execute must not error at transport layer");

    let nonexistent_response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id: normal_id,
            to_id: nonexistent_id,
            relationship: "relates".to_string(),
            confidence: None,
            evidence: None,
            proposed: false,
            estate_id: None,
        }),
        &registry, &meta, NOW + 2,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("nonexistent execute must not error at transport layer");

    // Whole rendered value must be byte-equal — the caller cannot distinguish
    // a restricted row from a missing one.
    assert_eq!(
        restricted_response, nonexistent_response,
        "link_refusal_matches_nonexistent_for_restricted_to_id: refusal values differ;\n  \
         restricted: {restricted_response}\n  nonexistent: {nonexistent_response}"
    );
}

/// Gate (c): a refused `moot_link_memories` writes no edge.
///
/// The tunnel count must be unchanged after a link refusal. This defends
/// against an implementation that writes the edge before consulting the gate.
#[test]
fn link_refused_writes_no_edge() {
    use locus_kit::adjectives::AdjectiveSensitivity;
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

    let (normal_id, restricted_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        let n = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal from_id for no-write test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-d-n"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture normal");

        let mut rf = CaptureFrame::new(
            "restricted to_id — refused link must not write",
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("slg-d-r"), "test", "test-embed-v1",
        );
        rf.sensitivity = AdjectiveSensitivity::Restricted;
        let r = coord.capture(&handle, rf, NOW + 1).expect("capture restricted");

        (
            Uuid::parse_str(&n.id).expect("parse normal uuid"),
            Uuid::parse_str(&r.id).expect("parse restricted uuid"),
        )
    };

    // Capture tunnel count BEFORE the refused link attempt.
    let before = {
        let coord = registry.coord.lock().expect("coord lock before");
        let estate = coord.estate_for(&handle).expect("estate_for before");
        estate.all_tunnels().expect("all_tunnels before").len()
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id: normal_id,
            to_id: restricted_id,
            relationship: "relates".to_string(),
            confidence: None,
            evidence: None,
            proposed: false,
            estate_id: None,
        }),
        &registry, &meta, NOW + 2,
        EstatePosture::Live, &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("execute must not error at transport layer");

    // The refusal must have fired.
    assert_eq!(
        response["isError"], true,
        "link_refused_writes_no_edge: expected isError=true; got: {response}"
    );

    // Capture tunnel count AFTER the refused link.
    let after = {
        let coord = registry.coord.lock().expect("coord lock after");
        let estate = coord.estate_for(&handle).expect("estate_for after");
        estate.all_tunnels().expect("all_tunnels after").len()
    };

    assert_eq!(
        after, before,
        "link_refused_writes_no_edge: tunnel count changed after refused link \
         (before={before}, after={after})"
    );
}
