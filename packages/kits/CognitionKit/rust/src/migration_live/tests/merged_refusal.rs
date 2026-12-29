// codechi:test rit
//! A branch that reached `Merged` through the GLK cherry-pick verb is terminal, like
//! `Won`. The by-id promotion and the confirmed discard refuse it with the lowercase
//! status text.

use genius_locus_kit::branches::BranchStatus;

use crate::migration_live::support::{
    all_frame, branch_of, coord_with_parent, r115_confirmation_action, r115_merge_to_merged,
    run_plan, NOW,
};
use crate::migration_live::{confirm_migration_discard, confirm_migration_promotion_by_id};

// By id, loser: a Merged id named as a discard target refuses the whole
// call with the confirmDiscard text. The winner is not promoted, the Merged loser stays
// Merged, and the parent is unchanged.
#[test]
fn ck_r115_merged_by_id_refuses_merged_loser_and_changes_nothing() {
    let (mut coord, h) = coord_with_parent();
    let m = r115_merge_to_merged(&mut coord, h, "m", &[("g1", "gamma")]);
    let b_run = run_plan(&mut coord, h, "b", &[("f1", "delta")]);
    let b = branch_of(&b_run, "b");
    {
        let winner = coord.branch_handle_for(b).expect("tracked");
        assert_eq!(winner.status(), BranchStatus::Active, "setup: the winner is Active");
        assert!(!winner.is_disqualified(), "setup: the winner is not disqualified");
    }
    let parent_before = coord.recall(&h, all_frame(), NOW).unwrap().len();

    let action = r115_confirmation_action(confirm_migration_promotion_by_id(
        &mut coord,
        b,
        &[m],
        &h,
        NOW,
    ));
    assert_eq!(action, format!("discard branch {m} in terminal status merged"));

    assert_eq!(
        coord.branch_handle_for(b).expect("tracked").status(),
        BranchStatus::Active,
        "the refused winner is not promoted"
    );
    assert_eq!(
        coord.branch_handle_for(m).expect("tracked").status(),
        BranchStatus::Merged,
        "the Merged loser is not changed"
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        parent_before,
        "the parent is unchanged by a refused promotion"
    );
}

// By id, winner: a Merged winner is refused with the lowercase status,
// and the refusal leaves it Merged.
#[test]
fn ck_r115_merged_by_id_winner_reports_merged_status() {
    let (mut coord, h) = coord_with_parent();
    let m = r115_merge_to_merged(&mut coord, h, "m", &[("g1", "gamma")]);

    let action = r115_confirmation_action(confirm_migration_promotion_by_id(
        &mut coord,
        m,
        &[],
        &h,
        NOW,
    ));
    assert_eq!(action, format!("promote branch {m} in terminal status merged"));
    assert_eq!(
        coord.branch_handle_for(m).expect("tracked").status(),
        BranchStatus::Merged,
        "the refused winner stays Merged"
    );
}

// Confirmed discard: a Merged id is refused with the lowercase status,
// and the refusal leaves it Merged.
#[test]
fn ck_r115_merged_confirm_discard_reports_merged_status() {
    let (mut coord, h) = coord_with_parent();
    let m = r115_merge_to_merged(&mut coord, h, "m", &[("g1", "gamma")]);

    let action = r115_confirmation_action(confirm_migration_discard(&mut coord, &[m], NOW));
    assert_eq!(action, format!("discard branch {m} in terminal status merged"));
    assert_eq!(
        coord.branch_handle_for(m).expect("tracked").status(),
        BranchStatus::Merged,
        "the refused Merged id stays Merged"
    );
}
