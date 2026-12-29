// codechi:test rit
//! Sensitivity write-gate on `moot_review_tunnel`: the refusal matches a nonexistent endpoint and
//! leaves the tunnel unchanged.

use crate::surface::*;
use super::support::*;

/// Gate (e): the `review_tunnel` refusal for an above-ceiling far-endpoint is
/// byte-equal to the refusal for a nonexistent tunnel id.
///
/// Oracle-closure: the caller cannot distinguish a gated review from a missing
/// tunnel by inspecting the error response.
#[test]
fn review_refusal_matches_nonexistent_for_above_ceiling_far_endpoint() {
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

    // Seed two Normal endpoints and a Proposed tunnel, then raise one endpoint.
    let tunnel_id: Uuid = {
        let coord = registry.coord.lock().expect("coord lock");

        let source = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal source — oracle-closure test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-f-src"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture source");

        let target = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal target — oracle-closure test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-f-tgt"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture target");

        let estate = coord.estate_for(&handle).expect("estate_for");
        let mut frame = TunnelCaptureFrame::new(
            "slg-wing", "slg-room-src2", "slg-wing", "slg-room-tgt2",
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
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    // Raise source endpoint so Part 2 fires when the tunnel is reviewed.
    let (source_id,) = {
        let coord = registry.coord.lock().expect("coord lock ids");
        let estate = coord.estate_for(&handle).expect("estate_for ids");
        let tunnels = estate.all_tunnels().expect("all_tunnels");
        let t = tunnels.iter().find(|t| {
            Uuid::parse_str(&t.id).ok() == Some(tunnel_id)
        }).expect("tunnel must exist");
        let src_id_str = t.source_drawer_id.clone().expect("source_drawer_id");
        (Uuid::parse_str(&src_id_str).expect("parse source id"),)
    };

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
    assert_eq!(raise_response["isError"], false,
        "oracle-closure: sensitivity raise must succeed; got: {raise_response}");

    // Response for a tunnel with above-ceiling far endpoint.
    let above_ceiling_response = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id,
            decision: V2TunnelDecision::Endorse,
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 4,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("above-ceiling execute must not error at transport layer");

    // Response for a freshly generated nonexistent tunnel id.
    let nonexistent_id = Uuid::new_v4();
    let nonexistent_response = run_typed_mutation(
        MemoryMutationRequest::Review(V2ReviewTunnelRequest {
            tunnel_id: nonexistent_id,
            decision: V2TunnelDecision::Endorse,
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 4,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("nonexistent execute must not error at transport layer");

    // Whole rendered value must be byte-equal.
    assert_eq!(
        above_ceiling_response, nonexistent_response,
        "review_refusal_matches_nonexistent_for_above_ceiling_far_endpoint: \
         refusal values differ;\n  above_ceiling: {above_ceiling_response}\n  \
         nonexistent: {nonexistent_response}"
    );
}

/// Gate (f): a refused `moot_review_tunnel` (above-ceiling far endpoint) changes
/// no tunnel state — neither lifecycle nor endorsement.
///
/// This defends against an implementation that endorses the tunnel before
/// checking the far-endpoint gate.
#[test]
fn review_refused_changes_no_tunnel_state() {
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

    // Seed two Normal endpoints and a Proposed tunnel. Raise the source endpoint
    // inside this block, returning only the tunnel_id so the coord lock is
    // released before the run_memory_mutation review call that needs it.
    let tunnel_id: Uuid = {
        let (source_id_str, tunnel_id_str) = {
            let coord = registry.coord.lock().expect("coord lock seed");

            let source = coord.capture(
                &handle,
                CaptureFrame::new(
                    "normal source — no-state-change test",
                    CaptureChannel::Typed, "default",
                    LatticeAnchor::udc("slg-g-src"), "test", "test-embed-v1",
                ),
                NOW,
            ).expect("capture source");

            let target = coord.capture(
                &handle,
                CaptureFrame::new(
                    "normal target — no-state-change test",
                    CaptureChannel::Typed, "default",
                    LatticeAnchor::udc("slg-g-tgt"), "test", "test-embed-v1",
                ),
                NOW + 1,
            ).expect("capture target");

            // Inner block so estate is dropped before coord.
            let tunnel_id_str = {
                let estate = coord.estate_for(&handle).expect("estate_for seed");
                let mut frame = TunnelCaptureFrame::new(
                    "slg-wing", "slg-room-src3", "slg-wing", "slg-room-tgt3",
                    "relates", "test",
                );
                frame.source_drawer_id = Some(source.id.clone());
                frame.target_drawer_id = Some(target.id.clone());
                frame.lifecycle = TunnelLifecycle::Proposed;
                let tunnel = estate.capture_tunnel(frame, NOW + 2).expect("capture_tunnel");
                tunnel.id.clone()
                // estate dropped here (before coord)
            };

            (source.id.clone(), tunnel_id_str)
            // coord dropped here — mutex released
        };

        let source_uuid = Uuid::parse_str(&source_id_str).expect("parse source uuid");
        let tunnel_uuid = Uuid::parse_str(&tunnel_id_str).expect("parse tunnel uuid");

        // Raise source to Restricted while it is still readable.
        // The coord mutex is now free so run_memory_mutation can acquire it.
        let meta_raise = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
        let ledger_raise = SurfacedRecallLedger::new();
        let grant_raise = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();
        let raise = run_typed_mutation(
            MemoryMutationRequest::Update(V2UpdateMemoryRequest {
                memory_id: source_uuid,
                mutation: V2UpdateMutation::CorrectSensitivity(
                    locus_kit::adjectives::AdjectiveSensitivity::Restricted),
                note: None,
                estate_id: None,
            }),
            &registry, &meta_raise, NOW + 3,
            EstatePosture::Live, &ledger_raise, &grant_raise,
        ).expect("raise must not error");
        assert_eq!(raise["isError"], false, "raise must succeed; got: {raise}");

        tunnel_uuid
    };

    // Capture tunnel state BEFORE the refused review.
    let (lifecycle_before, endorsed_before) = {
        let coord = registry.coord.lock().expect("coord lock before");
        let estate = coord.estate_for(&handle).expect("estate_for before");
        let t = estate.get_tunnel(&tunnel_id.hyphenated().to_string())
            .expect("get_tunnel before")
            .expect("tunnel must exist before");
        (t.lifecycle(), t.is_endorsed())
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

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

    // The refusal must have fired.
    assert_eq!(
        response["isError"], true,
        "review_refused_changes_no_tunnel_state: expected isError=true; got: {response}"
    );

    // Capture tunnel state AFTER the refused review.
    let (lifecycle_after, endorsed_after) = {
        let coord = registry.coord.lock().expect("coord lock after");
        let estate = coord.estate_for(&handle).expect("estate_for after");
        let t = estate.get_tunnel(&tunnel_id.hyphenated().to_string())
            .expect("get_tunnel after")
            .expect("tunnel must still exist after");
        (t.lifecycle(), t.is_endorsed())
    };

    assert_eq!(
        lifecycle_after, lifecycle_before,
        "review_refused_changes_no_tunnel_state: lifecycle changed after refused review \
         (before={lifecycle_before:?}, after={lifecycle_after:?})"
    );
    assert_eq!(
        endorsed_after, endorsed_before,
        "review_refused_changes_no_tunnel_state: endorsement changed after refused review \
         (before={endorsed_before}, after={endorsed_after})"
    );
}
