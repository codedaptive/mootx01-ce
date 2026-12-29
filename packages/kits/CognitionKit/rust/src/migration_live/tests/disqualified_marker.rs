// codechi:test rit
//! The run marks a disqualified branch and never discards it (C-5, B-3). The
//! confirmed discard is the only discard. These tests check the marker, the report's
//! disqualified entry, and that both promotions refuse a marked winner.

use genius_locus_kit::branches::BranchStatus;

use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::support::{
    all_frame, branch_of, coord_with_parent, run_plan, LOSSY_REASON, NOW,
};
use crate::migration_live::{confirm_migration_promotion, confirm_migration_promotion_by_id};

// The origin corpus is the same for every plan in a run, so an empty entry
// disqualifies every plan in that run. A clean survivor therefore comes from a second
// run on the same estate.

// K1-A (in-memory): after the run, the disqualified branch is Active and carries the
// reason. The clean survivor is Active and unmarked.
#[test]
fn ck_k1_a_live_run_marks_disqualified_branch_and_leaves_survivor_unmarked() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let clean = run_plan(&mut coord, h, "clean", &[("e1", "alpha"), ("e2", "beta")]);
    assert_eq!(lossy.disqualified.len(), 1, "the lossy plan must be disqualified");
    assert_eq!(clean.winner.as_deref(), Some("clean"), "the clean plan must survive");

    let dq_id = branch_of(&lossy, "lossy");
    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(
        dq.status(),
        BranchStatus::Active,
        "the run must not discard a disqualified branch"
    );
    assert!(dq.is_disqualified(), "the run must mark a disqualified branch");
    assert_eq!(dq.disqualification_reason(), Some(LOSSY_REASON));

    let survivor = coord.branch_handle_for(branch_of(&clean, "clean")).expect("tracked");
    assert_eq!(survivor.status(), BranchStatus::Active, "a survivor stays Active");
    assert!(!survivor.is_disqualified(), "a survivor must not be marked");
    assert_eq!(survivor.disqualification_reason(), None);
}

// K1-C (by name): the report check refuses a marked winner with SilentConceptLoss
// carrying the lost concepts. The branch stays Active and marked, and the parent is
// unchanged.
#[test]
fn ck_k1_c_by_name_refuses_marked_winner_and_keeps_branch_active() {
    let (mut coord, h) = coord_with_parent();
    let report = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let dq_id = branch_of(&report, "lossy");
    assert!(
        coord.branch_handle_for(dq_id).expect("tracked").is_disqualified(),
        "the run must mark the disqualified branch before any confirm"
    );

    let err = confirm_migration_promotion(&mut coord, &report, "lossy", &h, NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::SilentConceptLoss {
            branch_id,
            lost_concepts,
        }) => {
            assert_eq!(branch_id, dq_id.to_string());
            assert_eq!(lost_concepts, vec!["e3".to_string()]);
        }
        other => panic!("expected SilentConceptLoss, got {other:?}"),
    }

    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(dq.status(), BranchStatus::Active, "a refused winner stays Active");
    assert!(dq.is_disqualified(), "a refused winner stays marked");
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 0, "the parent is unchanged");
}

// K1-C (by id): a by-id confirm that refuses the marked winner discards no loser. The
// second plan is a clean survivor on the same estate, and it stays Active.
#[test]
fn ck_k1_c_by_id_refused_winner_discards_no_loser() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let clean = run_plan(&mut coord, h, "clean", &[("e1", "alpha"), ("e2", "beta")]);
    let dq_id = branch_of(&lossy, "lossy");
    let loser_id = branch_of(&clean, "clean");
    assert!(
        coord.branch_handle_for(dq_id).expect("tracked").is_disqualified(),
        "the run must mark the disqualified branch before any confirm"
    );

    let err = confirm_migration_promotion_by_id(&mut coord, dq_id, &[loser_id], &h, NOW)
        .unwrap_err();
    assert!(
        matches!(err, RecipeRunError::Recipe(RecipeError::SilentConceptLoss { .. })),
        "expected SilentConceptLoss, got {err:?}"
    );

    let loser = coord.branch_handle_for(loser_id).expect("tracked");
    assert_eq!(loser.status(), BranchStatus::Active, "a refused promotion discards no loser");
    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(dq.status(), BranchStatus::Active, "a refused winner stays Active");
    assert!(dq.is_disqualified(), "a refused winner stays marked");
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 0, "the parent is unchanged");
}

// K1-B: the report's disqualified entry names the plan and carries the shared reason
// text. The branch id is the one in plan_results, and that branch is the marked one.
#[test]
fn ck_k1_b_report_disqualified_entry_carries_branch_id_and_reason() {
    let (mut coord, h) = coord_with_parent();
    let report = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    assert_eq!(report.disqualified.len(), 1, "the lossy plan must be disqualified");
    let entry = &report.disqualified[0];
    assert_eq!(entry.name, "lossy");
    assert_eq!(entry.reason(), LOSSY_REASON);

    let dq_id = branch_of(&report, "lossy");
    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(dq.disqualification_reason(), Some(LOSSY_REASON));
}
