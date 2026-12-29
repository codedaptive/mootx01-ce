// codechi:test rit
//! Sensitivity write-gate on `moot_link_memories`: a link between two readable rows succeeds.

use crate::surface::*;
use super::support::*;

/// Gate (g): a `moot_link_memories` between two readable rows succeeds and
/// writes exactly one tunnel.
///
/// This is the green-side gate check confirming the sensitivity gate does not
/// over-block valid links. It must succeed so that tests (a)–(c) cannot be
/// satisfied by an implementation that refuses ALL links.
///
/// If the gate is too broad, this test goes red.
#[test]
fn link_succeeds_between_two_readable_rows() {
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

    let (from_id, to_id): (Uuid, Uuid) = {
        let coord = registry.coord.lock().expect("coord lock");

        let from = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal from — green-side gate test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-h-from"), "test", "test-embed-v1",
            ),
            NOW,
        ).expect("capture from");

        let to = coord.capture(
            &handle,
            CaptureFrame::new(
                "normal to — green-side gate test",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("slg-h-to"), "test", "test-embed-v1",
            ),
            NOW + 1,
        ).expect("capture to");

        (
            Uuid::parse_str(&from.id).expect("parse from uuid"),
            Uuid::parse_str(&to.id).expect("parse to uuid"),
        )
    };

    let before = {
        let coord = registry.coord.lock().expect("coord lock before");
        let estate = coord.estate_for(&handle).expect("estate_for before");
        estate.all_tunnels().expect("all_tunnels before").len()
    };

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Link(V2LinkMemoriesRequest {
            from_id,
            to_id,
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

    assert_eq!(
        response["isError"], false,
        "link_succeeds_between_two_readable_rows: expected isError=false for link \
         between two Normal rows; got: {response}"
    );

    let (after, origin_class) = {
        let coord = registry.coord.lock().expect("coord lock after");
        let estate = coord.estate_for(&handle).expect("estate_for after");
        let tunnels = estate.all_tunnels().expect("all_tunnels after");
        (tunnels.len(), tunnels.last().expect("captured tunnel").origin_class())
    };

    assert_eq!(
        after, before + 1,
        "link_succeeds_between_two_readable_rows: expected exactly one new tunnel \
         (before={before}, after={after})"
    );
    assert_eq!(
        origin_class,
        locus_kit::tunnel_operational::TunnelOriginClass::Derived,
        "caller-proposed links must persist derived provenance",
    );
}
