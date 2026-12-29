// codechi:test rit
//! The by-name promotion refuses a Won or Merged loser, as the by-id promotion does.
//! The refusal names the loser with the by-id text. It runs before the winner is
//! promoted, so a refused call leaves every status unchanged.

use genius_locus_kit::branches::BranchStatus;

use crate::migration_live::support::{
    branch_of, coord_with_parent, r135_merge_first_row, r135_refusal_action, r135_run_plans,
    NOW,
};
use crate::migration_live::{confirm_migration_promotion, confirm_migration_promotion_by_id};

// By name, Merged loser: winner A is clean and Active. Loser M is merged into the
// parent before the call, so M is Merged. The by-name call on A names M with the by-id text.
#[test]
fn ck_r135_by_name_merged_loser_refused() {
    let (mut coord, h) = coord_with_parent();
    let report = r135_run_plans(
        &mut coord,
        h,
        &["a", "m"],
        &[("e1", "alpha"), ("e2", "beta")],
    );
    let m = branch_of(&report, "m");
    r135_merge_first_row(&mut coord, h, m);

    let action = r135_refusal_action(confirm_migration_promotion(
        &mut coord, &report, "a", &h, NOW,
    ));
    assert_eq!(
        action,
        format!("discard branch {m} in terminal status merged")
    );
}

// By name, refused call: plans A, B and C, with B Won by id. The by-name call on
// winner A is refused on B. A stays Active (not promoted), B stays Won, and C stays Active
// (not discarded). The refusal is a single decision, so no status moves.
#[test]
fn ck_r135_by_name_refusal_leaves_statuses_unchanged() {
    let (mut coord, h) = coord_with_parent();
    let report = r135_run_plans(
        &mut coord,
        h,
        &["a", "b", "c"],
        &[("e1", "alpha"), ("e2", "beta")],
    );
    let a = branch_of(&report, "a");
    let b = branch_of(&report, "b");
    let c = branch_of(&report, "c");
    confirm_migration_promotion_by_id(&mut coord, b, &[], &h, NOW)
        .expect("setup: a clean plan promotes by id");
    for (label, bid, expected) in [
        ("A", a, BranchStatus::Active),
        ("B", b, BranchStatus::Won),
        ("C", c, BranchStatus::Active),
    ] {
        assert_eq!(
            coord.branch_handle_for(bid).expect("tracked").status(),
            expected,
            "setup: {label} has its expected status"
        );
    }

    let action = r135_refusal_action(confirm_migration_promotion(
        &mut coord, &report, "a", &h, NOW,
    ));
    assert_eq!(action, format!("discard branch {b} in terminal status won"));

    assert_eq!(
        coord.branch_handle_for(a).expect("tracked").status(),
        BranchStatus::Active,
        "the refused winner A is not promoted"
    );
    assert_eq!(
        coord.branch_handle_for(b).expect("tracked").status(),
        BranchStatus::Won,
        "the Won loser B is not changed"
    );
    assert_eq!(
        coord.branch_handle_for(c).expect("tracked").status(),
        BranchStatus::Active,
        "the Active loser C is not discarded"
    );
}
