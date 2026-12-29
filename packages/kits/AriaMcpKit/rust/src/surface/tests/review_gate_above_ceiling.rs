// codechi:test rit
//! Sensitivity write-gate on `moot_review_tunnel`: a tunnel or far endpoint above the caller's ceiling.

use crate::surface::*;
use super::support::*;

/// Gate: `moot_review_tunnel` refuses when the tunnel's own sensitivity
/// (stamped from its endpoints by DrawerStore::add_tunnel) exceeds the
/// caller's ceiling.
///
/// The own-sensitivity check fires before the lower call and returns a
/// `mutation_unavailable` error.
#[test]
fn review_gate_blocks_above_ceiling_tunnel() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
    use locus_kit::tunnel_operational::TunnelLifecycle;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{V2ReviewTunnelRequest, V2TunnelDecision};
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let tunnel_id: Uuid = {
        let coord = registry.coord.lock().expect("coord lock");

        // Seed a .Restricted source so the tunnel's stamped sensitivity
        // is .Restricted (DrawerStore::add_tunnel uses the max endpoint).
        let mut rf = CaptureFrame::new(
            "restricted source for review tunnel gate",
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("slg-rs"), "test", "test-embed-v1",
        );
        rf.sensitivity = AdjectiveSensitivity::Restricted;
        let source = coord.capture(&handle, rf, NOW).expect("capture restricted source");

        let target = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal target for review tunnel gate",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-rt"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture normal target");

        // Capture the tunnel in .Proposed lifecycle so the lower endorse
        // call would succeed if the gate were absent. With the gate active
        // the own-sensitivity check fires before the lower call.
        let estate = coord.estate_for(&handle).expect("estate_for");
        let mut frame = TunnelCaptureFrame::new(
            "slg-wing", "slg-room", "slg-wing", "slg-room",
            "relates", "test",
        );
        frame.source_drawer_id = Some(source.id.clone());
        frame.target_drawer_id = Some(target.id.clone());
        frame.lifecycle = TunnelLifecycle::Proposed;
        let tunnel = estate.capture_tunnel(frame, NOW + 2).expect("capture_tunnel");

        Uuid::parse_str(&tunnel.id).expect("parse tunnel uuid")
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    // Ceiling is .Elevated (no grant). The .Restricted tunnel must refuse.
    let response = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id,
            decision: V2TunnelDecision::Endorse,
            note: None,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 3,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("execute must not error at the transport layer");

    assert_eq!(
        response["isError"], true,
        "review_gate_blocks_above_ceiling_tunnel: expected isError=true for \
         endorse of a .Restricted tunnel; got: {response}"
    );
}

/// Gate (d): `moot_review_tunnel` refuses when a far-endpoint drawer's
/// sensitivity is above the caller's ceiling, even if the tunnel's OWN
/// sensitivity (stamped at creation time from the then-Normal endpoints)
/// is within the ceiling.
///
/// This is Part 2 of the two-part tunnel gate in
/// `CoordinatorMemoryMutationLower::review` — the half that is not covered
/// by `review_gate_blocks_above_ceiling_tunnel` (which covers Part 1, where
/// the tunnel's own sensitivity exceeds the ceiling).
///
/// Seed deliberately: both endpoints start Normal so the tunnel stamp stays
/// Normal (within Elevated ceiling). Then raise one endpoint to Restricted.
/// Now the tunnel passes Part 1 but fails Part 2.
///
/// Guards against the Part 2 loop being removed from
/// `CoordinatorMemoryMutationLower::review`.
#[test]
fn review_gate_blocks_above_ceiling_far_endpoint() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
    use locus_kit::tunnel_operational::TunnelLifecycle;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::{
        V2ReviewTunnelRequest, V2TunnelDecision,
        V2UpdateMemoryRequest, V2UpdateMutation,
    };
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    // Step 1: seed two Normal endpoints and a Proposed tunnel between them.
    // Both endpoints are Normal ≤ Elevated ceiling, so the tunnel stamp is Normal.
    let (source_id, target_id, tunnel_id): (Uuid, Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock seed");

        let source = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal source — will be raised to Restricted after tunnel creation",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-e-src"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture source");

        let target = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal target for far-endpoint gate test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-e-tgt"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture target");

        // Create a Proposed tunnel while both endpoints are Normal.
        // The tunnel's own adjective sensitivity is stamped from the max of the
        // endpoints at creation time — Normal here — so Part 1 of the gate passes.
        let estate = coord.estate_for(&handle).expect("estate_for seed");
        let mut frame = TunnelCaptureFrame::new(
            "slg-wing", "slg-room-src", "slg-wing", "slg-room-tgt",
            "relates", "test",
        );
        frame.source_drawer_id = Some(source.id.clone());
        frame.target_drawer_id = Some(target.id.clone());
        frame.lifecycle = TunnelLifecycle::Proposed;
        let tunnel = estate.capture_tunnel(frame, NOW + 2).expect("capture_tunnel");

        (
            Uuid::parse_str(&source.id).expect("parse source uuid"),
            Uuid::parse_str(&target.id).expect("parse target uuid"),
            Uuid::parse_str(&tunnel.id).expect("parse tunnel uuid"),
        )
    };

    // Step 2: raise the source endpoint to Restricted through the estate's own
    // mutate surface. The row is readable (Normal ≤ Elevated) so the raise succeeds.
    // After this, the tunnel's own sensitivity is still Normal (unchanged), but the
    // source drawer is now Restricted (above Elevated ceiling).
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    let raise_response = run_typed_mutation(
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: source_id,
            mutation: V2UpdateMutation::CorrectSensitivity(
                locus_kit::adjectives::AdjectiveSensitivity::Restricted),
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 3,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("raise must not error at transport layer");

    assert_eq!(
        raise_response["isError"], false,
        "review_gate_blocks_above_ceiling_far_endpoint: sensitivity raise must succeed; \
         got: {raise_response}"
    );

    // Step 3: attempt to endorse the tunnel. The tunnel's own sensitivity is Normal
    // (Part 1 passes), but the source endpoint is now Restricted (Part 2 fires).
    let response = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id,
            decision: V2TunnelDecision::Endorse,
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 4,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("review execute must not error at transport layer");

    assert_eq!(
        response["isError"], true,
        "review_gate_blocks_above_ceiling_far_endpoint: expected isError=true for \
         review of a tunnel with a .Restricted far endpoint; got: {response}"
    );

    // Suppress unused-variable warning from the target_id binding.
    let _ = target_id;
}
