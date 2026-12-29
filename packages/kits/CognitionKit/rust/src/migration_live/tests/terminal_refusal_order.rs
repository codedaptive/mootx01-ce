// codechi:test rit
//! Refusal order: when several Won ids are refused, the by-id promotion and the
//! confirmed discard both name the first in sorted id-text order, as the Swift port does.

use genius_locus_kit::branches::BranchStatus;

use crate::migration_live::support::{
    all_frame, branch_of, coord_with_parent, r115_confirmation_action, r115_two_won_sorted,
    run_plan, NOW,
};
use crate::migration_live::{confirm_migration_discard, confirm_migration_promotion_by_id};

// By id: when two Won ids are refused, the one named is the first in sorted
// id-text order. The ids are passed in descending order, so an input-order check
// would name the higher id.
#[test]
fn ck_r115_v2_by_id_refusal_names_first_refused_id_in_sorted_order() {
    let (mut coord, h) = coord_with_parent();
    let (lo, hi) = r115_two_won_sorted(&mut coord, h);
    let b_run = run_plan(&mut coord, h, "b", &[("f1", "gamma")]);
    let b = branch_of(&b_run, "b");
    assert_eq!(
        coord.branch_handle_for(b).expect("tracked").status(),
        BranchStatus::Active,
        "setup: the winner is Active"
    );
    let parent_before = coord.recall(&h, all_frame(), NOW).unwrap().len();

    let action = r115_confirmation_action(confirm_migration_promotion_by_id(
        &mut coord,
        b,
        &[hi, lo],
        &h,
        NOW,
    ));
    assert_eq!(action, format!("discard branch {lo} in terminal status won"));

    assert_eq!(
        coord.branch_handle_for(b).expect("tracked").status(),
        BranchStatus::Active,
        "the refused winner is not promoted"
    );
    assert_eq!(
        coord.branch_handle_for(lo).expect("tracked").status(),
        BranchStatus::Won,
        "the lower Won id is not discarded"
    );
    assert_eq!(
        coord.branch_handle_for(hi).expect("tracked").status(),
        BranchStatus::Won,
        "the higher Won id is not discarded"
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        parent_before,
        "the parent is unchanged by a refused promotion"
    );
}

// Confirmed discard: when two Won ids are refused, the one named is the
// first in sorted id-text order. The ids are passed in descending order.
#[test]
fn ck_r115_v2_confirm_discard_refusal_names_first_refused_id_in_sorted_order() {
    let (mut coord, h) = coord_with_parent();
    let (lo, hi) = r115_two_won_sorted(&mut coord, h);

    let action = r115_confirmation_action(confirm_migration_discard(&mut coord, &[hi, lo], NOW));
    assert_eq!(action, format!("discard branch {lo} in terminal status won"));

    assert_eq!(
        coord.branch_handle_for(lo).expect("tracked").status(),
        BranchStatus::Won,
        "the lower Won id is not discarded"
    );
    assert_eq!(
        coord.branch_handle_for(hi).expect("tracked").status(),
        BranchStatus::Won,
        "the higher Won id is not discarded"
    );
}
