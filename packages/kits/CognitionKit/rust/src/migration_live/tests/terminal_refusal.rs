// codechi:test rit
//! What the by-id promotion's terminal-status guard refuses: a Won loser refuses the
//! whole call and changes nothing, while an Active survivor that is not disqualified is
//! still discarded. The guard matches the Swift port.

use genius_locus_kit::branches::BranchStatus;

use crate::migration_live::support::{
    all_frame, branch_of, coord_with_parent, r115_confirmation_action, r115_promote_to_won,
    run_plan, NOW,
};
use crate::migration_live::{
    confirm_migration_promotion_by_id, MigrationDiscardOutcome, MigrationDiscardStatus,
};

// A by-id confirm that names a Won loser is refused as a whole. The refusal
// uses the confirmDiscard text. The winner is not promoted, the Won loser stays Won,
// and an Active loser named alongside it stays Active.
#[test]
fn ck_r115_v1_by_id_names_won_loser_and_changes_nothing() {
    let (mut coord, h) = coord_with_parent();
    let a = r115_promote_to_won(&mut coord, h, "a", &[("e1", "alpha"), ("e2", "beta")]);
    let b_run = run_plan(&mut coord, h, "b", &[("f1", "gamma"), ("f2", "delta")]);
    let c_run = run_plan(&mut coord, h, "c", &[("g1", "epsilon")]);
    let b = branch_of(&b_run, "b");
    let c = branch_of(&c_run, "c");
    for (label, bid) in [("B", b), ("C", c)] {
        let branch = coord.branch_handle_for(bid).expect("tracked");
        assert_eq!(branch.status(), BranchStatus::Active, "setup: {label} is Active");
        assert!(!branch.is_disqualified(), "setup: {label} is not disqualified");
    }
    let parent_before = coord.recall(&h, all_frame(), NOW).unwrap().len();

    let action = r115_confirmation_action(confirm_migration_promotion_by_id(
        &mut coord,
        b,
        &[a, c],
        &h,
        NOW,
    ));
    assert_eq!(action, format!("discard branch {a} in terminal status won"));

    assert_eq!(
        coord.branch_handle_for(b).expect("tracked").status(),
        BranchStatus::Active,
        "the refused winner is not promoted"
    );
    assert_eq!(
        coord.branch_handle_for(a).expect("tracked").status(),
        BranchStatus::Won,
        "the Won loser is not discarded"
    );
    assert_eq!(
        coord.branch_handle_for(c).expect("tracked").status(),
        BranchStatus::Active,
        "an Active loser named alongside the Won loser stays Active"
    );
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        parent_before,
        "the parent is unchanged by a refused promotion"
    );
}

// A by-id promotion still discards a named Active survivor that is not
// disqualified. The refusal covers only Won and Merged ids.
#[test]
fn ck_r115_v4_by_id_discards_named_active_survivor() {
    let (mut coord, h) = coord_with_parent();
    let win_run = run_plan(&mut coord, h, "win", &[("e1", "alpha"), ("e2", "beta")]);
    let other_run = run_plan(&mut coord, h, "other", &[("f1", "gamma")]);
    let win = branch_of(&win_run, "win");
    let survivor = branch_of(&other_run, "other");
    {
        let s = coord.branch_handle_for(survivor).expect("tracked");
        assert_eq!(s.status(), BranchStatus::Active, "setup: the survivor is Active");
        assert!(!s.is_disqualified(), "setup: the survivor is not disqualified");
    }

    let outcomes = confirm_migration_promotion_by_id(&mut coord, win, &[survivor], &h, NOW)
        .expect("an Active survivor that is not disqualified is not refused");
    assert_eq!(
        outcomes,
        vec![MigrationDiscardOutcome {
            branch_id: survivor,
            status: MigrationDiscardStatus::Discarded,
        }]
    );
    let s = coord.branch_handle_for(survivor).expect("tracked");
    assert_eq!(s.status(), BranchStatus::Discarded);
    assert!(!s.is_disqualified(), "discard clears the marker");
    assert_eq!(
        coord.recall(&h, all_frame(), NOW).unwrap().len(),
        2,
        "the winner's two entries are promoted"
    );
}
