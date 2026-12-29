// codechi:test rit
//! Sensitivity write-gate on `moot_link_memories`: a Restricted `from_id` endpoint.

use crate::surface::*;
use super::support::*;

// -----------------------------------------------------------------------
// Sensitivity write-gate tests: moot_link_memories and moot_review_tunnel.
// Both tests drive `run_memory_mutation`
// with a genuine `SensitivityGrantLedger` (no grant = .Elevated ceiling).
// -----------------------------------------------------------------------

/// Gate: `moot_link_memories` refuses when the `from_id` endpoint exceeds
/// the caller's sensitivity ceiling.
///
/// `resolve_memory` returns `NotFound` for .Restricted rows when the
/// ceiling is .Elevated; `run_memory_mutation` maps that to
/// `isError: true`.
#[test]
fn link_gate_blocks_restricted_from_id() {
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

    let (restricted_id, normal_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        // Seed a .Restricted source — above the default .Elevated ceiling.
        let mut rf = CaptureFrame::new(
            "restricted endpoint — link from_id must be blocked",
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("slg-r"), "test", "test-embed-v1",
        );
        rf.sensitivity = AdjectiveSensitivity::Restricted;
        let r = coord.capture(&handle, rf, NOW).expect("capture restricted");

        let n = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal endpoint — within ceiling",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-n"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture normal");

        (
            Uuid::parse_str(&r.id).expect("parse restricted uuid"),
            Uuid::parse_str(&n.id).expect("parse normal uuid"),
        )
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    // Count tunnels before the refused link attempt.
    let before = {
        let coord = registry.coord.lock().expect("coord lock before");
        let estate = coord.estate_for(&handle).expect("estate_for before");
        estate.all_tunnels().expect("all_tunnels before").len()
    };

    // Ceiling is .Elevated (no grant). The .Restricted from_id must refuse.
    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id: restricted_id,
            to_id: normal_id,
            relationship: "relates".to_string(),
            confidence: None,
            evidence: None,
            proposed: false,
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
        "link_gate_blocks_restricted_from_id: expected isError=true for \
         link to a .Restricted endpoint; got: {response}"
    );
    assert_eq!(
        response["structuredContent"]["error"]["code"], "memory_not_found",
        "link_gate_blocks_restricted_from_id: error code must be memory_not_found; got: {}",
        response["structuredContent"]["error"]["code"]
    );
    let after = {
        let coord = registry.coord.lock().expect("coord lock after");
        let estate = coord.estate_for(&handle).expect("estate_for after");
        estate.all_tunnels().expect("all_tunnels after").len()
    };
    assert_eq!(
        after, before,
        "link_gate_blocks_restricted_from_id: tunnel count changed after refused link \
         (before={before}, after={after})"
    );
}

/// Gate: `moot_link_memories proposed=true` refuses when the `from_id` endpoint
/// sits above the caller's sensitivity ceiling.
///
/// This is the `proposed: true` twin of `link_gate_blocks_restricted_from_id`.
///
/// Why this test is load-bearing: the gate's correctness rests on
/// `resolve_memory` being called before `self.lower.link`.  If someone later
/// reorders those calls or adds a lifecycle branch that bypasses the gate for
/// the proposed path, the `proposed: false` test stays green and only this test
/// catches it.  Code ordering is not a gate.
///
/// `resolve_memory` is called before the proposed/active branch, so the
/// .Restricted `from_id` is never admitted regardless of the proposed flag.
#[test]
fn link_gate_blocks_restricted_from_id_when_proposed() {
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

    let (restricted_id, normal_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        // Seed a .Restricted source — above the default .Elevated ceiling.
        let mut rf = CaptureFrame::new(
            "restricted endpoint — proposed link from_id must also be blocked",
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("slg-p-r"), "test", "test-embed-v1",
        );
        rf.sensitivity = AdjectiveSensitivity::Restricted;
        let r = coord.capture(&handle, rf, NOW).expect("capture restricted");

        let n = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal endpoint — within ceiling (proposed target)",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-p-n"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture normal");

        (
            Uuid::parse_str(&r.id).expect("parse restricted uuid"),
            Uuid::parse_str(&n.id).expect("parse normal uuid"),
        )
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    // Count tunnels before the refused link attempt.
    let before = {
        let coord = registry.coord.lock().expect("coord lock before");
        let estate = coord.estate_for(&handle).expect("estate_for before");
        estate.all_tunnels().expect("all_tunnels before").len()
    };

    // Ceiling is .Elevated (no grant). proposed=true must not bypass the gate.
    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id: restricted_id,
            to_id: normal_id,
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
        "link_gate_blocks_restricted_from_id_when_proposed: expected isError=true \
         for proposed link from a .Restricted endpoint; got: {response}"
    );
    assert_eq!(
        response["structuredContent"]["error"]["code"], "memory_not_found",
        "link_gate_blocks_restricted_from_id_when_proposed: error code must be \
         memory_not_found; got: {}",
        response["structuredContent"]["error"]["code"]
    );
    let after = {
        let coord = registry.coord.lock().expect("coord lock after");
        let estate = coord.estate_for(&handle).expect("estate_for after");
        estate.all_tunnels().expect("all_tunnels after").len()
    };
    assert_eq!(
        after, before,
        "link_gate_blocks_restricted_from_id_when_proposed: tunnel count changed after \
         refused link (before={before}, after={after})"
    );
}
