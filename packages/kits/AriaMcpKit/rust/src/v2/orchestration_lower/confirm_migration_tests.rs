// codechi:test rit
//! Tests of migration confirmation: branch lifecycle failures, cleanup receipts,
//! discard-only releases and refusals.
use genius_locus_kit::branches::BranchStatus;
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;
use crate::v2::orchestration::{
    V2ConfirmMigrationRequest, V2DiscardOutcomeStatus, V2OrchestrationFailure, V2OrchestrationProvider,
};

use super::test_support::{blank_entry, confirm_request, entry, migration_request, plan, TEST_NOW_MILLIS};
use super::SelectedOrchestrationLower;

#[test]
fn confirmation_preserves_existing_branch_lifecycle_failures() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let request = |winner_branch_id: Option<Uuid>| V2ConfirmMigrationRequest {
        winner_branch_id,
        discard_branch_ids: Vec::new(),
        estate_id: None,
    };

    assert_eq!(
        lower.confirm_migration(request(Some(Uuid::from_u128(1))), selected, TEST_NOW_MILLIS),
        Err(V2OrchestrationFailure::UnknownBranch)
    );

    let discarded = {
        let mut coordinator = registry.coord.lock().expect("in-memory coordinator lock");
        let branch = coordinator
            .glk_derive_branch("discarded", &registry.default.handle, 1)
            .expect("derive branch");
        coordinator.glk_discard_branch(branch, 2).expect("discard branch");
        branch
    };
    assert_eq!(
        lower.confirm_migration(request(Some(discarded)), selected, TEST_NOW_MILLIS),
        Err(V2OrchestrationFailure::DisqualifiedBranch)
    );

    let terminal = {
        let mut coordinator = registry.coord.lock().expect("in-memory coordinator lock");
        let branch = coordinator
            .glk_derive_branch("terminal", &registry.default.handle, 3)
            .expect("derive branch");
        coordinator
            .glk_promote_branch(branch, &registry.default.handle, 4)
            .expect("promote branch");
        branch
    };
    assert_eq!(
        lower.confirm_migration(request(Some(terminal)), selected, TEST_NOW_MILLIS),
        Err(V2OrchestrationFailure::TerminalBranch)
    );
}

#[test]
fn confirmation_orders_actual_cleanup_receipts_by_branch_uuid() {
    let registry = EstateRegistry::new_inmemory_bare();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let (winner, first_loser, second_loser) = {
        let mut coordinator = registry.coord.lock().expect("in-memory coordinator lock");
        let winner = coordinator
            .glk_derive_branch("winner", &registry.default.handle, 1)
            .expect("derive winner");
        let first_loser = coordinator
            .glk_derive_branch("first loser", &registry.default.handle, 2)
            .expect("derive first loser");
        let second_loser = coordinator
            .glk_derive_branch("second loser", &registry.default.handle, 3)
            .expect("derive second loser");
        (winner, first_loser, second_loser)
    };
    let unknown = Uuid::nil();
    let receipt = lower
        .confirm_migration(
            V2ConfirmMigrationRequest {
                winner_branch_id: Some(winner),
                // Deliberately noncanonical: the lower receipt must not
                // preserve this request order.
                discard_branch_ids: vec![winner, second_loser, unknown, first_loser],
                estate_id: None,
            },
            selected,
            TEST_NOW_MILLIS,
        )
        .expect("promotion and observed cleanup");

    let mut expected_outcome_ids = vec![winner, second_loser, unknown, first_loser];
    expected_outcome_ids.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    let mut expected_discarded_ids = vec![first_loser, second_loser];
    expected_discarded_ids.sort_by(|left, right| left.as_bytes().cmp(right.as_bytes()));
    assert_eq!(receipt.promoted_branch_id, Some(winner));
    assert_eq!(
        receipt.discard_outcomes.iter().map(|outcome| outcome.branch_id).collect::<Vec<_>>(),
        expected_outcome_ids
    );
    assert_eq!(receipt.discarded_branch_ids, expected_discarded_ids);
    assert_eq!(
        receipt.discard_outcomes.iter().find(|outcome| outcome.branch_id == winner).unwrap().status,
        V2DiscardOutcomeStatus::WinnerSkipped
    );
    assert_eq!(
        receipt.discard_outcomes.iter().find(|outcome| outcome.branch_id == unknown).unwrap().status,
        V2DiscardOutcomeStatus::Unknown
    );
    assert!(receipt.verify().is_ok());
}

/// V-a. A by-id promotion refuses to discard a branch that already won. The
/// refusal carries CognitionKit's text, and neither branch changes state.
#[test]
fn confirmation_refuses_to_discard_a_branch_already_won() {
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let first = lower
        .run_migration(migration_request(vec![entry("first-e1", "first content one")], vec![plan("plan-alpha")]), selected, TEST_NOW_MILLIS)
        .expect("the first clean run");
    let won = first.winner_branch_id.expect("a clean run names its winner");
    lower
        .confirm_migration(confirm_request(Some(won), Vec::new()), selected, TEST_NOW_MILLIS)
        .expect("the first winner promotes");

    let second = lower
        .run_migration(migration_request(vec![entry("second-e1", "second content one")], vec![plan("plan-beta")]), selected, TEST_NOW_MILLIS)
        .expect("the second clean run");
    let challenger = second.winner_branch_id.expect("a clean run names its winner");
    assert_eq!(
        lower.confirm_migration(confirm_request(Some(challenger), vec![won]), selected, TEST_NOW_MILLIS),
        Err(V2OrchestrationFailure::ConfirmationRefused(format!("discard branch {won} in terminal status won")))
    );
    let coordinator = registry.coord.lock().expect("in-memory coordinator lock");
    assert_eq!(coordinator.branch_handle_for(challenger).map(|branch| branch.status()), Some(BranchStatus::Active));
    assert_eq!(coordinator.branch_handle_for(won).map(|branch| branch.status()), Some(BranchStatus::Won));
}

/// V-b. A run with no winner leaves every plan disqualified. A discard-only
/// confirmation releases all of them, and a repeat reports them already discarded.
#[test]
fn discard_only_confirmation_releases_every_disqualified_candidate() {
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let data = lower
        .run_migration(
            migration_request(
                vec![entry("e1", "content one"), blank_entry("blank")],
                vec![plan("plan-alpha"), plan("plan-beta")],
            ),
            selected,
            TEST_NOW_MILLIS,
        )
        .expect("a run whose every plan is disqualified still succeeds");
    assert_eq!(data.winner_branch_id, None);
    let disqualified: Vec<Uuid> = data.disqualified.iter().map(|candidate| candidate.branch_id).collect();
    assert_eq!(disqualified.len(), 2);
    let mut expected = disqualified.clone();
    expected.sort();

    let released = lower
        .confirm_migration(confirm_request(None, disqualified.clone()), selected, TEST_NOW_MILLIS)
        .expect("discard-only confirmation");
    assert_eq!(released.promoted_branch_id, None);
    assert_eq!(released.discarded_branch_ids, expected);
    assert!(released.discard_outcomes.iter().all(|outcome| outcome.status == V2DiscardOutcomeStatus::Discarded));
    {
        let coordinator = registry.coord.lock().expect("in-memory coordinator lock");
        for id in &disqualified {
            assert_eq!(coordinator.branch_handle_for(*id).map(|branch| branch.status()), Some(BranchStatus::Discarded));
        }
    }

    let repeated = lower
        .confirm_migration(confirm_request(None, disqualified), selected, TEST_NOW_MILLIS)
        .expect("repeated discard-only confirmation");
    assert!(repeated.discard_outcomes.iter().all(|outcome| outcome.status == V2DiscardOutcomeStatus::AlreadyDiscarded));
    assert_eq!(repeated.discarded_branch_ids, expected);
}

/// V-b2. A discard-only confirmation refuses an active candidate that no
/// disqualification marks. With several refused ids, the first in byte order
/// is named, and nothing is discarded.
#[test]
fn discard_only_confirmation_refuses_an_active_candidate_and_names_the_first_sorted_id() {
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let a = lower
        .run_migration(migration_request(vec![entry("alpha-e1", "alpha content one")], vec![plan("plan-alpha")]), selected, TEST_NOW_MILLIS)
        .expect("the first clean run")
        .winner_branch_id
        .expect("a clean run names its winner");
    let b = lower
        .run_migration(migration_request(vec![entry("beta-e1", "beta content one")], vec![plan("plan-beta")]), selected, TEST_NOW_MILLIS)
        .expect("the second clean run")
        .winner_branch_id
        .expect("a clean run names its winner");
    let first_sorted = std::cmp::min(a, b);

    assert_eq!(
        lower.confirm_migration(confirm_request(None, vec![b, a]), selected, TEST_NOW_MILLIS),
        Err(V2OrchestrationFailure::ConfirmationRefused(format!(
            "discard branch {first_sorted} that is not disqualified"
        )))
    );
    let coordinator = registry.coord.lock().expect("in-memory coordinator lock");
    assert_eq!(coordinator.branch_handle_for(a).map(|branch| branch.status()), Some(BranchStatus::Active));
    assert_eq!(coordinator.branch_handle_for(b).map(|branch| branch.status()), Some(BranchStatus::Active));
}

/// A discard-only confirmation releases each disqualified branch at the
/// instant passed to the confirmation, not the run's instant (Swift twin:
/// discardOnlyConfirmationStampsTheContextInstant).
#[test]
fn discard_only_confirmation_stamps_the_dispatch_instant() {
    // 2027-05-11T01:46:40Z: later than TEST_NOW_MILLIS, so a release stamped
    // with the run's instant fails the check below.
    const CONFIRM_NOW_MILLIS: i64 = 1_810_000_000_000;
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let data = lower
        .run_migration(
            migration_request(
                vec![entry("e1", "content one"), blank_entry("blank")],
                vec![plan("plan-alpha"), plan("plan-beta")],
            ),
            selected,
            TEST_NOW_MILLIS,
        )
        .expect("a run whose every plan is disqualified still succeeds");
    let disqualified: Vec<Uuid> = data.disqualified.iter().map(|candidate| candidate.branch_id).collect();
    assert_eq!(disqualified.len(), 2);

    lower
        .confirm_migration(confirm_request(None, disqualified.clone()), selected, CONFIRM_NOW_MILLIS)
        .expect("discard-only confirmation");
    let coordinator = registry.coord.lock().expect("in-memory coordinator lock");
    for id in &disqualified {
        let branch = coordinator.branch_handle_for(*id).expect("a released branch keeps its handle");
        let manifest = branch.branch_estate_for_tests().manifest().expect("the released branch estate's manifest");
        assert_eq!(manifest.created_at, CONFIRM_NOW_MILLIS);
    }
}

/// V-e. A marked branch is Active, so it passes the lifecycle pre-check. The
/// lower refuses the promotion as a disqualified branch, not as a terminal one.
#[test]
fn confirmation_names_a_disqualified_winner_as_disqualified() {
    let registry = EstateRegistry::new_inmemory();
    let lower = SelectedOrchestrationLower::new(&registry);
    let selected = registry.default.estate_id;
    let data = lower
        .run_migration(
            migration_request(vec![entry("e1", "content one"), blank_entry("blank")], vec![plan("plan-alpha")]),
            selected,
            TEST_NOW_MILLIS,
        )
        .expect("a run whose plan is disqualified still succeeds");
    let marked = data.disqualified.first().expect("the blank entry disqualifies the plan").branch_id;
    assert_eq!(
        lower.confirm_migration(confirm_request(Some(marked), Vec::new()), selected, TEST_NOW_MILLIS),
        Err(V2OrchestrationFailure::DisqualifiedBranch)
    );
}
