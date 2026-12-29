// codechi:test zit
//! g6 and g7: outcome values compare by value, and a one-element batch answers as a
//! single filing does.

use locus_kit::drawer_store::{AtomicConflictProposalBatchOutcome, AtomicConflictProposalOutcome, AtomicConflictProposalRequest, FiledConflictProposalOutcome};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};
use uuid::Uuid;

use crate::s241_proposal_filing_tests::stored_label;
use super::support::{BACKENDS, Fixture, NOW, PROPOSED, edit_content, open_fixture, request};

/// Stores a superseded tunnel whose label carries the candidate's replay identity
/// marker, so a filing of that selection answers `Settled`.
fn seed_superseded_replay(fixture: &Fixture, candidate: &AtomicConflictProposalRequest) {
    let mut superseded = Tunnel::new(
        Uuid::new_v4().to_string(),
        "Wing".to_owned(), "Room".to_owned(), "Wing".to_owned(), "Room".to_owned(),
        stored_label(&candidate.label, &candidate.replay_identity),
        "test".to_owned(), NOW,
    );
    superseded.source_drawer_id = Some(candidate.source_drawer_id.clone());
    superseded.target_drawer_id = Some(candidate.target_drawer_id.clone());
    superseded.kind = TunnelKind::Contradicts;
    superseded.operational_bitmap = TunnelLifecycle::Superseded.raw_value() << 3;
    fixture.store.add_tunnel(&superseded).unwrap();
}

/// G6: the batch types compare by value and clone, and `Debug` names the variant.
#[test]
fn g6_equatable() {
    let created_outcome = FiledConflictProposalOutcome::Created { tunnel_id: "t1".to_owned(), lifecycle: PROPOSED.to_owned() };
    assert_eq!(created_outcome.clone(), created_outcome);
    assert_ne!(created_outcome, FiledConflictProposalOutcome::Settled);

    let filed = AtomicConflictProposalBatchOutcome::Filed(vec![created_outcome, FiledConflictProposalOutcome::Settled]);
    assert_eq!(filed.clone(), filed);
    assert_eq!(AtomicConflictProposalBatchOutcome::Stale { index: 1 }, AtomicConflictProposalBatchOutcome::Stale { index: 1 });
    assert_ne!(AtomicConflictProposalBatchOutcome::Stale { index: 0 }, AtomicConflictProposalBatchOutcome::Stale { index: 1 });
    assert_ne!(filed, AtomicConflictProposalBatchOutcome::Stale { index: 0 });
    assert!(format!("{:?}", AtomicConflictProposalBatchOutcome::Stale { index: 1 }).contains("Stale"));
}

/// The single filer's answer, in the batch's terms. A single answer is the
/// one-element batch, so its stale answer is index 0.
fn single_shape(outcome: &AtomicConflictProposalOutcome) -> String {
    match outcome {
        AtomicConflictProposalOutcome::Created { lifecycle, .. } => format!("created/{lifecycle}"),
        AtomicConflictProposalOutcome::Existing { lifecycle, .. } => format!("existing/{lifecycle}"),
        AtomicConflictProposalOutcome::Settled => "settled".to_owned(),
        AtomicConflictProposalOutcome::Stale => "stale@0".to_owned(),
    }
}

fn batch_shape(outcome: &AtomicConflictProposalBatchOutcome) -> String {
    match outcome {
        AtomicConflictProposalBatchOutcome::Stale { index } => format!("stale@{index}"),
        AtomicConflictProposalBatchOutcome::Filed(items) => match items.as_slice() {
            [FiledConflictProposalOutcome::Created { lifecycle, .. }] => format!("created/{lifecycle}"),
            [FiledConflictProposalOutcome::Existing { lifecycle, .. }] => format!("existing/{lifecycle}"),
            [FiledConflictProposalOutcome::Settled] => "settled".to_owned(),
            other => format!("filed {other:?}"),
        },
    }
}

#[derive(Debug, Clone, Copy)]
enum Case {
    Created,
    Existing,
    Settled,
    Stale,
}

fn expected_shape(case: Case) -> &'static str {
    match case {
        Case::Created => "created/proposed",
        Case::Existing => "existing/proposed",
        Case::Settled => "settled",
        Case::Stale => "stale@0",
    }
}

fn file_single(fixture: &Fixture, candidate: &AtomicConflictProposalRequest) -> String {
    single_shape(&fixture.store.atomic_file_conflict_proposal(candidate, NOW + 1).unwrap())
}

fn file_batch(fixture: &Fixture, candidate: &AtomicConflictProposalRequest) -> String {
    batch_shape(&fixture.store.atomic_file_conflict_proposals(std::slice::from_ref(candidate), NOW + 1).unwrap())
}

/// Sets up `case` on the fixture, files through `file`, and returns the answer to
/// the filing that the case names.
fn answer_for(fixture: &Fixture, case: Case, file: fn(&Fixture, &AtomicConflictProposalRequest) -> String) -> String {
    let [a, b, _, _] = &fixture.drawers;
    let candidate = request(a, b, "evidence-1");
    match case {
        Case::Created => file(fixture, &candidate),
        Case::Existing => {
            file(fixture, &candidate);
            file(fixture, &candidate)
        }
        Case::Settled => {
            seed_superseded_replay(fixture, &candidate);
            file(fixture, &candidate)
        }
        Case::Stale => {
            edit_content(fixture, a);
            file(fixture, &candidate)
        }
    }
}

/// G7: the single filer and a one-element batch answer each case the same way.
#[test]
fn g7_one_element() {
    for backend in BACKENDS {
        for case in [Case::Created, Case::Existing, Case::Settled, Case::Stale] {
            let single = answer_for(&open_fixture(backend), case, file_single);
            let batch = answer_for(&open_fixture(backend), case, file_batch);
            assert_eq!(single, expected_shape(case), "single answer for {case:?} on {backend:?}");
            assert_eq!(batch, single, "one-element batch answer for {case:?} on {backend:?}");
        }
    }
}
