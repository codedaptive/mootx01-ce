// codechi:test rit
//! Unit tests for how tombstone outcomes render and are emitted by a memory mutation.

use crate::surface::*;
use super::support::*;

/// Gate: the two-word tombstone outcomes render with an underscore. The
/// Debug-plus-lowercase path alone would produce `"tombstonedpartially"`
/// and `"nothingtombstoned"`.
#[test]
fn two_word_tombstone_outcomes_render_with_underscore_matching_swift_port() {
    assert_eq!(
        memory_mutation_reply::mutation_outcome_wire_value(
            crate::v2::memory_mutations::V2MemoryMutationOutcome::TombstonedPartially
        ),
        "tombstoned_partially",
    );
    assert_eq!(
        memory_mutation_reply::mutation_outcome_wire_value(
            crate::v2::memory_mutations::V2MemoryMutationOutcome::NothingTombstoned
        ),
        "nothing_tombstoned",
    );
}

/// Gate: a full tombstone emits `"tombstoned"`, not either two-word value.
#[test]
fn tombstoned_outcome_renders_as_tombstoned_not_partially() {
    assert_eq!(
        memory_mutation_reply::mutation_outcome_wire_value(
            crate::v2::memory_mutations::V2MemoryMutationOutcome::Tombstoned
        ),
        "tombstoned",
    );
}

/// Gate: `run_memory_mutation` emits `"tombstoned_partially"` (with
/// underscore) in the actual JSON response for a tombstone whose outcome is
/// `TombstonedPartially`: the emission path, not only the helper
/// `mutation_outcome_wire_value`.
///
/// Setup: seed an accepted drawer (D1) and an active sibling (D2) in the same
/// lineage.  S-3 refuses D1 during expunge, so tombstoning D2 yields
/// `TombstonedPartially`.
#[test]
fn execute_memory_mutation_emits_tombstoned_partially_for_emission_path() {
    use locus_kit::adjectives::Trust;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::{CaptureFrame, MutationKind};
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2EraseMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    // Milliseconds — matches INIT_NOW used by InMemoryDrawerStore.
    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    // Seed D1 (accepted) and D2 (active sibling in the same lineage).
    // S-3 refuses D1 during expunge (a drawer that was ever accepted is
    // never expunged), so tombstoning D2 yields TombstonedPartially.
    let d2_id: String = {
        let coord = registry.coord.lock().expect("coord lock");

        let d1 = coord.capture(
            &handle,
            CaptureFrame::new(
                "accepted anchor kept by audit gate during partial lineage expunge",
                CaptureChannel::Typed,
                "default",
                LatticeAnchor::udc("000"),
                "test",
                "test-embed-v1",
            ),
            NOW,
        ).expect("capture d1");

        coord.mutate_at(&handle, &d1.id, MutationKind::CorrectTrust(Trust::Canonical), None, NOW)
            .expect("correct trust to canonical");
        coord.mutate_at(&handle, &d1.id, MutationKind::Accept, None, NOW)
            .expect("accept d1");

        let mut d2_frame = CaptureFrame::new(
            "active sibling to erase — triggers TombstonedPartially because D1 is refused",
            CaptureChannel::Typed,
            "default",
            LatticeAnchor::udc("000"),
            "test",
            "test-embed-v1",
        );
        d2_frame.lineage_id = Some(d1.lineage_id);

        let d2 = coord.capture(&handle, d2_frame, NOW + 100)
            .expect("capture d2");
        d2.id.clone()
    }; // Mutex guard dropped here before run_memory_mutation re-acquires it.

    let d2_uuid = Uuid::parse_str(&d2_id).expect("parse d2 uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    // This call drives the erase path in run_memory_mutation.
    let response = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: d2_uuid,
            confirmation: true,
            reason: None,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 200,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("erase must succeed");

    // The "outcome" field is at structuredContent.data.outcome in the
    // v2 response envelope (see v2/render/success.rs: success wraps data inside
    // structuredContent). An emission path that bypasses
    // `mutation_outcome_wire_value` yields "tombstonedpartially".
    assert_eq!(
        response["structuredContent"]["data"]["outcome"],
        "tombstoned_partially",
        "run_memory_mutation must emit \"tombstoned_partially\" (with underscore) for TombstonedPartially"
    );
}

/// Negative case: a full tombstone (no refused siblings) must emit
/// `"tombstoned"`.  Exercises the same emission path as the partial gate
/// above.
#[test]
fn execute_memory_mutation_emits_tombstoned_for_full_erase_emission_path() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    use crate::estate_posture::EstatePosture;
    use crate::estate_registry::EstateRegistry;
    use crate::surfaced_recall_ledger::SurfacedRecallLedger;
    use crate::v2::memory_mutations::V2EraseMemoryRequest;
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;

    const NOW: i64 = 1_700_000_000_000_i64;

    let registry = EstateRegistry::new_inmemory();
    let handle = registry.default.handle.clone();

    let d1_id: String = {
        let coord = registry.coord.lock().expect("coord lock");
        let d1 = coord.capture(
            &handle,
            CaptureFrame::new(
                "memory with no accepted siblings — full erase expected",
                CaptureChannel::Typed,
                "default",
                LatticeAnchor::udc("000"),
                "test",
                "test-embed-v1",
            ),
            NOW,
        ).expect("capture d1");
        d1.id.clone()
    };

    let d1_uuid = Uuid::parse_str(&d1_id).expect("parse uuid");
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Write);
    let ledger = SurfacedRecallLedger::new();

    let response = run_typed_mutation(
        MemoryMutationRequest::Erase(V2EraseMemoryRequest {
            memory_id: d1_uuid,
            confirmation: true,
            reason: None,
            estate_id: None,
        }),
        &registry,
        &meta,
        NOW + 200,
        EstatePosture::Live,
        &ledger,
        &crate::sensitivity_grant_ledger::SensitivityGrantLedger::new(),
    ).expect("full erase must succeed");

    assert_eq!(
        response["structuredContent"]["data"]["outcome"],
        "tombstoned",
        "run_memory_mutation must emit \"tombstoned\" for a full tombstone with no refused siblings"
    );
}
