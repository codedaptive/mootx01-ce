// codechi:test rit
// verb_parity.rs — conformance gate for the Rust verb surface.
//
// Shared vectors below mirror the Swift `VerbSurfaceTests.swift`
// AriaLexiconLib assertions. The unit of conformance is the (verb, noun)
// acceptance matrix and the nine-verb method-name set, not the
// per-drawer dispatch payload. When the Swift surface changes a verb
// name, an acceptance row, or the surface target list, this file must
// change in lock-step.
//
// The live dispatch surface is `EstateCoordinator`; tests that exercise
// boundary guards or per-verb behavior call it directly.

use std::sync::Arc;

use genius_locus_kit::{
    Acceptance, AssociateFrame, EstateCoordinator, EstateHandle, Noun, ProposeFrame,
    SchedulerProposalKind as ProposalKind, SurfaceTarget, Verb, VerbDispatchError, VerbError,
    VERB_NAMES,
};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};

// Epoch milliseconds: 2026-01-01T00:00:00Z, the Swift twins' writeInstant.
const NOW: i64 = 1_767_225_600_000;

#[test]
fn verb_surface_surfaces_discipline_violation_typed() {
    use locus_kit::{
        drawer_operational::CaptureChannel,
        estate_types::LatticeAnchor,
        frames::{CaptureFrame, MutationKind},
    };

    let (coord, handle) = open_one();
    let drawer = coord.capture(
        &handle,
        CaptureFrame::new(
            "already-live drawer", CaptureChannel::Typed, "test-room",
            LatticeAnchor::udc("0"), "test-agent", "test-embed-v1",
        ),
        NOW,
    ).expect("capture active drawer");

    let error = coord.mutate_at(&handle, &drawer.id, MutationKind::Revive, None, NOW)
        .expect_err("reviving an active drawer must be refused");
    assert_eq!(error, VerbDispatchError::Verb(VerbError::DisciplineViolation {
        verb: "mutate".to_string(),
        from: 0,
        to: 0,
        reason: "revive: row is already live (Active); revive applies only to historical Cluster-B states".to_string(),
    }));
}

fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

#[test]
fn occupied_lineage_ids_on_a_stale_handle_raises_estate_not_open() {
    let (mut coord, handle) = open_one();
    coord.close(&handle).unwrap();
    assert_eq!(coord.occupied_lineage_ids(&handle, &[uuid::Uuid::new_v4()]).unwrap_err(),
        VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
}

#[test]
fn occupied_lineage_ids_on_an_open_handle_returns_store_occupancy() {
    use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), 0, 100).unwrap();
    let drawer = coord.capture(&handle, CaptureFrame::new("occupied lineage", CaptureChannel::Typed,
        "test", LatticeAnchor::udc("0"), "test", "test-v1"), NOW).unwrap();
    let asked = [drawer.lineage_id, uuid::Uuid::new_v4()];
    let expected = store.occupied_lineage_ids(&asked).unwrap();
    assert_eq!(expected.lineage_ids, std::collections::HashSet::from([drawer.lineage_id]));
    assert_eq!(expected.rows_read, 1);
    assert_eq!(coord.occupied_lineage_ids(&handle, &asked).unwrap(), expected);
}

/// `Verb` enumerates exactly the nine cases the Swift mirror does, in
/// the same order. Swift declares the cases in `Verb.swift`; the Rust
/// `Verb::ALL` array mirrors that declaration order.
#[test]
fn verb_count_and_names_match_swift() {
    assert_eq!(Verb::ALL.len(), 9);
    let expected: [&str; 9] = [
        "capture",
        "reanchor",
        "mutate",
        "withdraw",
        "expunge",
        "recall",
        "propose",
        "associate",
        "learn",
    ];
    for (verb, name) in Verb::ALL.iter().zip(expected.iter()) {
        assert_eq!(verb.name(), *name);
    }
}

/// The flat method-name set the surface publishes equals the Swift
/// `glkMethodNames` array (`VerbSurfaceTests.testGLKMethodNamesMapToLexiconVerbs`).
#[test]
fn surface_verb_names_match_swift() {
    assert_eq!(VERB_NAMES.len(), 9);
    let expected: [&str; 9] = [
        "capture",
        "recall",
        "mutate",
        "withdraw",
        "expunge",
        "reanchor",
        "learn",
        "propose",
        "associate",
    ];
    for (got, want) in VERB_NAMES.iter().zip(expected.iter()) {
        assert_eq!(got, want);
    }
}

/// `Noun` enumerates the eight storage shapes in the same order Swift
/// declares them in `Noun.swift`.
#[test]
fn noun_count_matches_swift() {
    assert_eq!(Noun::ALL.len(), 8);
    assert_eq!(Noun::PRIMARY, Noun::Drawer);
}

/// The §7.2 acceptance matrix encodes the same closed verb sets per
/// noun the Swift `Acceptance.verbs(for:)` returns.
#[test]
fn acceptance_matrix_matches_swift() {
    use Noun::*;
    use Verb::*;
    let table: [(Noun, &[Verb]); 8] = [
        (
            Drawer,
            &[Capture, Reanchor, Mutate, Withdraw, Expunge, Recall],
        ),
        (Tunnel, &[Capture, Mutate, Withdraw, Expunge, Recall]),
        (KgFact, &[Mutate, Withdraw, Expunge, Recall]),
        (Vector, &[]),
        (DiaryEntry, &[Recall]),
        (Proposal, &[Propose, Mutate, Withdraw, Expunge, Recall]),
        (Association, &[Associate, Mutate, Expunge, Recall]),
        (
            LearnedReference,
            &[Learn, Mutate, Withdraw, Expunge, Recall],
        ),
    ];
    for (noun, expected) in table.iter() {
        let got = Acceptance::verbs(*noun);
        assert_eq!(
            got, *expected,
            "acceptance row for {:?} drifted from Swift",
            noun
        );
    }
}

/// Vector accepts no verbs — every (Vector, *) pair is illegal per
/// the matrix. Mirrors
/// `VerbSurfaceTests.testEnumeratedIllegalPairsAreRejected`.
#[test]
fn vector_rejects_every_verb() {
    for verb in Verb::ALL.iter() {
        assert!(
            !Acceptance::accepts(Noun::Vector, *verb),
            "Vector should reject {:?}",
            verb
        );
    }
}

/// Every surface target is accepted by the §7.2 matrix. Mirrors
/// `VerbSurfaceTests.testSurfaceTargetsAreAcceptedByLexicon`.
#[test]
fn surface_targets_are_all_accepted() {
    assert!(SurfaceTarget::every_target_accepted());
    assert_eq!(SurfaceTarget::ALL.len(), 7);
}

// The boundary-guard tests (`reanchor_empty_raises_guard` and
// `expunge_without_confirmation_raises_guard`) are covered by coordinator
// CO-4 and CO-3 respectively in the coordinator's `#[cfg(test)]` module
// (`coordinator/tests/verbs.rs`). Those tests carry the Swift parity-name comments and run
// on the live EstateCoordinator, which is the authoritative dispatch
// surface. Duplicating them here against a removed Surface stub would
// test dead code. See `co4_empty_reanchor_is_refused` and
// `co3_expunge_requires_confirmation` in coordinator/tests/verbs.rs for the
// retained parity assertions.

/// `propose` is now live — a missing target row produces
/// `UnderlyingEstateFailure("propose", ...)`.
/// Mirrors `VerbSurfaceTests.proposeWithMissingTargetThrows`.
#[test]
fn propose_with_missing_target_produces_underlying_failure() {
    let (coord, h) = open_one();
    let frame = ProposeFrame {
        target: "nonexistent-row".into(),
        kind: ProposalKind::Amend,
        justification: None,
    };
    match coord.propose(&h, frame, NOW).unwrap_err() {
        VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, .. }) => {
            assert_eq!(verb, "propose")
        }
        other => panic!("expected UnderlyingEstateFailure('propose'), got {:?}", other),
    }
}

/// Mirrors `VerbSurfaceTests.associateFilesAtCallerInstant`.
#[test]
fn associate_files_at_caller_instant() {
    use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};

    let (coord, h) = open_one();
    let a = coord.capture(&h, CaptureFrame::new(
        "associate a", CaptureChannel::Typed, "test-room", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1",
    ), NOW).unwrap();
    let b = coord.capture(&h, CaptureFrame::new(
        "associate b", CaptureChannel::Typed, "test-room", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1",
    ), NOW).unwrap();
    let association = coord.associate(&h, AssociateFrame { a: a.id, b: b.id, weight: 0.5 }, 1_767_312_000_000).unwrap();
    assert_eq!(association.filed_at, 1_767_312_000_000);
    let stored = coord.recall_associations(&h).unwrap();
    assert_eq!(stored.iter().map(|a| a.filed_at).collect::<Vec<_>>(), vec![1_767_312_000_000]);
}

/// `associate` is now live — missing endpoint rows produce
/// `UnderlyingEstateFailure("associate", ...)`.
/// Mirrors `VerbSurfaceTests.associateWithMissingEndpointsThrows`.
#[test]
fn associate_with_missing_endpoints_produces_underlying_failure() {
    let (coord, h) = open_one();
    let frame = AssociateFrame {
        a: "missing-a".into(),
        b: "missing-b".into(),
        weight: 0.5,
    };
    match coord.associate(&h, frame, NOW).unwrap_err() {
        VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { verb, .. }) => {
            assert_eq!(verb, "associate")
        }
        other => panic!(
            "expected UnderlyingEstateFailure('associate'), got {:?}",
            other
        ),
    }
}

/// A stale handle raises `EstateNotOpen` for `propose` — handle validation
/// runs before any verb dispatch. Mirrors the Swift `estate(for:)` pattern.
#[test]
fn propose_on_closed_handle_raises_estate_not_open() {
    let (mut coord, h) = open_one();
    coord.close(&h).expect("close");
    let frame = ProposeFrame {
        target: "row-1".into(),
        kind: ProposalKind::Amend,
        justification: None,
    };
    assert_eq!(
        coord.propose(&h, frame, NOW).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
}

/// A stale handle raises `EstateNotOpen` for `associate` — handle validation
/// runs before any verb dispatch.
#[test]
fn associate_on_closed_handle_raises_estate_not_open() {
    let (mut coord, h) = open_one();
    coord.close(&h).expect("close");
    let frame = AssociateFrame {
        a: "row-a".into(),
        b: "row-b".into(),
        weight: 0.5,
    };
    assert_eq!(
        coord.associate(&h, frame, NOW).unwrap_err(),
        VerbDispatchError::EstateNotOpen {
            estate_uuid: h.estate_uuid
        }
    );
}
