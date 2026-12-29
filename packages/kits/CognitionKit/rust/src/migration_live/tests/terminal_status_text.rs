// codechi:test rit
//! Refusal text: a Won winner is reported with its status in lowercase, by id and by
//! name, and an unknown id is reported in lowercase hyphenated form, as the Swift port does.

use genius_locus_kit::branches::BranchStatus;
use uuid::Uuid;

use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::support::{
    branch_of, coord_with_parent, r115_confirmation_action, r115_promote_to_won, run_plan, NOW,
};
use crate::migration_live::{
    confirm_migration_discard, confirm_migration_promotion, confirm_migration_promotion_by_id,
};

// By id: a Won winner is refused with the status in lowercase, and the
// refusal leaves it Won.
#[test]
fn ck_r115_v3_by_id_won_winner_reports_lowercase_status() {
    let (mut coord, h) = coord_with_parent();
    let w = r115_promote_to_won(&mut coord, h, "w", &[("e1", "alpha")]);

    let action = r115_confirmation_action(confirm_migration_promotion_by_id(
        &mut coord,
        w,
        &[],
        &h,
        NOW,
    ));
    assert_eq!(action, format!("promote branch {w} in terminal status won"));
    assert_eq!(
        coord.branch_handle_for(w).expect("tracked").status(),
        BranchStatus::Won,
        "the refused winner stays Won"
    );
}

// By name: the report-based promotion reports a Won winner in lowercase.
// The winner is promoted by id first, so the report's branch reaches Won.
#[test]
fn ck_r115_v3_by_name_won_winner_reports_lowercase_status() {
    let (mut coord, h) = coord_with_parent();
    let report = run_plan(&mut coord, h, "flat", &[("e1", "alpha"), ("e2", "beta")]);
    let w = branch_of(&report, "flat");
    confirm_migration_promotion_by_id(&mut coord, w, &[], &h, NOW)
        .expect("setup: a clean plan promotes by id");

    let err = confirm_migration_promotion(&mut coord, &report, "flat", &h, NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action }) => {
            assert_eq!(action, format!("promote branch {w} in terminal status won"));
        }
        other => panic!("expected UserConfirmationRequired, got {other:?}"),
    }
}

// Unknown ids: an unknown winner and an unknown discard id are reported
// with the id in lowercase hyphenated form.
#[test]
fn ck_r115_v3_unknown_ids_name_lowercase_id() {
    let (mut coord, h) = coord_with_parent();
    let unknown = Uuid::new_v4();

    let action = r115_confirmation_action(confirm_migration_promotion_by_id(
        &mut coord,
        unknown,
        &[],
        &h,
        NOW,
    ));
    assert_eq!(action, format!("promote unknown branch {unknown}"));

    let action = r115_confirmation_action(confirm_migration_discard(&mut coord, &[unknown], NOW));
    assert_eq!(action, format!("discard unknown branch {unknown}"));
}
