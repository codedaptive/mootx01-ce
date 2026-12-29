// codechi:test rit
//! The confirmed discard (`confirm_migration_discard`): per-id outcomes, all-or-nothing
//! refusal, unknown and duplicate ids, the empty list, and sorted outcomes.

use genius_locus_kit::branches::BranchStatus;
use uuid::Uuid;

use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::support::{branch_of, coord_with_parent, run_plan, NOW};
use crate::migration_live::{
    confirm_migration_discard, MigrationDiscardOutcome, MigrationDiscardStatus,
};

// K1-D: confirm_migration_discard discards a disqualified branch and clears its marker.
// A repeat call reports AlreadyDiscarded, so the operation is idempotent.
#[test]
fn ck_k1_d_confirm_discard_discards_then_reports_already_discarded() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let dq_id = branch_of(&lossy, "lossy");

    let first = confirm_migration_discard(&mut coord, &[dq_id], NOW).expect("discard");
    assert_eq!(
        first,
        vec![MigrationDiscardOutcome {
            branch_id: dq_id,
            status: MigrationDiscardStatus::Discarded,
        }]
    );
    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(dq.status(), BranchStatus::Discarded);
    assert!(!dq.is_disqualified(), "discard clears the marker");

    let second = confirm_migration_discard(&mut coord, &[dq_id], NOW).expect("repeat");
    assert_eq!(
        second,
        vec![MigrationDiscardOutcome {
            branch_id: dq_id,
            status: MigrationDiscardStatus::AlreadyDiscarded,
        }]
    );
}

// K1-E (all-or-nothing): a list that includes a survivor is refused as a whole. The
// disqualified branch named alongside it is not discarded and keeps its marker.
#[test]
fn ck_k1_e_confirm_discard_refuses_survivor_and_discards_nothing() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let clean = run_plan(&mut coord, h, "clean", &[("e1", "alpha"), ("e2", "beta")]);
    let dq_id = branch_of(&lossy, "lossy");
    let survivor_id = branch_of(&clean, "clean");

    let err = confirm_migration_discard(&mut coord, &[dq_id, survivor_id], NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action }) => {
            assert_eq!(
                action,
                format!("discard branch {survivor_id} that is not disqualified")
            );
        }
        other => panic!("expected UserConfirmationRequired, got {other:?}"),
    }

    let dq = coord.branch_handle_for(dq_id).expect("tracked");
    assert_eq!(dq.status(), BranchStatus::Active, "all-or-nothing: nothing is discarded");
    assert!(dq.is_disqualified(), "all-or-nothing: the marker is kept");
    let survivor = coord.branch_handle_for(survivor_id).expect("tracked");
    assert_eq!(survivor.status(), BranchStatus::Active, "the survivor stays Active");
}

// K1-E (unknown id): an id the coordinator does not track is refused with
// UserConfirmationRequired that names it.
#[test]
fn ck_k1_e_confirm_discard_refuses_unknown_id() {
    let (mut coord, _h) = coord_with_parent();
    let unknown = Uuid::new_v4();

    let err = confirm_migration_discard(&mut coord, &[unknown], NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action }) => {
            assert_eq!(action, format!("discard unknown branch {unknown}"));
        }
        other => panic!("expected UserConfirmationRequired, got {other:?}"),
    }
}

// Gap: a discard list that names one id twice reports that id once.
#[test]
fn ck_k1_g_confirm_discard_duplicate_ids_collapse_to_one_outcome() {
    let (mut coord, h) = coord_with_parent();
    let lossy = run_plan(&mut coord, h, "lossy", &[("e1", "alpha"), ("e3", "")]);
    let dq_id = branch_of(&lossy, "lossy");

    let outcomes =
        confirm_migration_discard(&mut coord, &[dq_id, dq_id], NOW).expect("discard");
    assert_eq!(
        outcomes,
        vec![MigrationDiscardOutcome {
            branch_id: dq_id,
            status: MigrationDiscardStatus::Discarded,
        }]
    );
}

// Gap: an empty discard list succeeds and reports no outcomes.
#[test]
fn ck_k1_g_confirm_discard_empty_list_is_ok_and_empty() {
    let (mut coord, _h) = coord_with_parent();
    let outcomes = confirm_migration_discard(&mut coord, &[], NOW).expect("empty list");
    assert_eq!(outcomes, Vec::new());
}

// Gap: several discarded ids come back sorted by id text. The input is given in
// descending order, so an unsorted result would fail the check.
#[test]
fn ck_k1_g_confirm_discard_outcomes_sorted_by_id_text() {
    let (mut coord, h) = coord_with_parent();
    let a = run_plan(&mut coord, h, "lossy_a", &[("e1", "alpha"), ("e3", "")]);
    let b = run_plan(&mut coord, h, "lossy_b", &[("e1", "alpha"), ("e3", "")]);
    let mut ids = [branch_of(&a, "lossy_a"), branch_of(&b, "lossy_b")];
    ids.sort_by_key(|bid| std::cmp::Reverse(bid.to_string()));

    let outcomes = confirm_migration_discard(&mut coord, &ids, NOW).expect("discard");
    let got: Vec<String> = outcomes.iter().map(|o| o.branch_id.to_string()).collect();
    let mut expected = got.clone();
    expected.sort();
    assert_eq!(got, expected, "outcomes are sorted by id text");
    assert_eq!(outcomes.len(), 2);
    assert!(outcomes
        .iter()
        .all(|o| o.status == MigrationDiscardStatus::Discarded));
}
