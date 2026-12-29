// codechi:test rit
//! Sensitivity write-gate: a readable Normal row passes the gate.

use crate::surface::*;
use super::support::*;

/// Gate passes: correct_sensitivity RAISE (normal → restricted) on a normal
/// row must succeed because the row is readable before the mutation lands.
///
/// Guards against the gate over-blocking readable rows.
#[test]
fn sensitivity_write_gate_passes_for_readable_normal_row() {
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
    let id_str = {
        let coord = registry.coord.lock().expect("coord lock");
        let d = coord.capture(
            &handle,
            CaptureFrame::new("normal row — gate must pass for readable row",
                CaptureChannel::Typed, "default", LatticeAnchor::udc("000"),
                "test", "test-embed-v1"),
            NOW,
        ).expect("capture");
        d.id.clone()
    };
    let uuid = Uuid::parse_str(&id_str).expect("parse uuid");

    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();
    let grant_ledger = crate::sensitivity_grant_ledger::SensitivityGrantLedger::new();

    // Raise sensitivity: normal → restricted.  The row is readable (normal ≤ elevated
    // ceiling) so the gate passes and the mutation succeeds.
    let response = run_typed_mutation(
        MemoryMutationRequest::Update(V2UpdateMemoryRequest {
            memory_id: uuid,
            mutation: V2UpdateMutation::CorrectSensitivity(
                locus_kit::adjectives::AdjectiveSensitivity::Restricted),
            note: None,
            estate_id: None,
        }),
        &registry, &meta, NOW + 100,
        EstatePosture::Live, &ledger, &grant_ledger,
    ).expect("run_memory_mutation must not return a JSONRPCError");

    assert_eq!(
        response["isError"], false,
        "correct_sensitivity raise on a normal row must succeed; got: {}", response
    );
}
