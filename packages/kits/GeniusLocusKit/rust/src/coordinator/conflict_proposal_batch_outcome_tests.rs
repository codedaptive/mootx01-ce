// codechi:test rit
//! Unit tests for conflict_proposal_batch_outcome.rs.

use super::*;

#[test]
fn stale_equality_compares_every_field() {
    let stale = ConflictProposalBatchOutcome::Stale {
        index: 1,
        source_drawer_id: "a".into(),
        target_drawer_id: "b".into(),
    };
    assert_eq!(stale, ConflictProposalBatchOutcome::Stale {
        index: 1, source_drawer_id: "a".into(), target_drawer_id: "b".into(),
    });
    assert_ne!(stale, ConflictProposalBatchOutcome::Stale {
        index: 2, source_drawer_id: "a".into(), target_drawer_id: "b".into(),
    });
    assert_ne!(stale, ConflictProposalBatchOutcome::Stale {
        index: 1, source_drawer_id: "x".into(), target_drawer_id: "b".into(),
    });
    assert_ne!(stale, ConflictProposalBatchOutcome::Stale {
        index: 1, source_drawer_id: "a".into(), target_drawer_id: "y".into(),
    });
}

#[test]
fn filed_equality_compares_results() {
    let filed = ConflictProposalBatchOutcome::Filed(vec![FiledConflictProposalOutcome::Settled]);
    assert_eq!(filed, ConflictProposalBatchOutcome::Filed(vec![FiledConflictProposalOutcome::Settled]));
    assert_ne!(filed, ConflictProposalBatchOutcome::Filed(vec![]));
    assert_ne!(filed, ConflictProposalBatchOutcome::Filed(vec![
        FiledConflictProposalOutcome::Settled,
        FiledConflictProposalOutcome::Settled,
    ]));
}

#[test]
fn filed_never_equals_stale() {
    assert_ne!(
        ConflictProposalBatchOutcome::Filed(vec![]),
        ConflictProposalBatchOutcome::Stale {
            index: 0, source_drawer_id: "a".into(), target_drawer_id: "b".into(),
        },
    );
}
