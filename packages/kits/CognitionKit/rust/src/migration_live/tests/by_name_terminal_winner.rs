// codechi:test rit
//! The by-name promotion refuses a discarded winner with SilentConceptLoss, and a
//! merged winner with the terminal-status text the by-id promotion gives. Each test
//! runs the plan, then moves its branch to the terminal status, so the verdict comes
//! from the coordinator's branch status and not from the report.

use genius_locus_kit::branches::BranchStatus;

use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::confirm_migration_promotion;
use crate::migration_live::support::{
    branch_of, coord_with_parent, r135_merge_first_row, run_plan, NOW,
};

// By name, discarded winner: a winner whose branch was discarded after the run is
// refused with SilentConceptLoss. The plan lost no concept, so `lost_concepts` is empty,
// and `branch_id` is the id text the report carries for that plan.
#[test]
fn ck_r131_by_name_discarded_winner_is_concept_loss() {
    let (mut coord, h) = coord_with_parent();
    let report = run_plan(&mut coord, h, "d", &[("e1", "alpha"), ("e2", "beta")]);
    let bid = branch_of(&report, "d");
    coord
        .glk_discard_branch(bid, NOW)
        .expect("setup: an Active branch discards");
    let reported_id = report
        .plan_results
        .iter()
        .find(|p| p.name == "d")
        .map(|p| p.branch_id.clone())
        .expect("plan result");

    let err = confirm_migration_promotion(&mut coord, &report, "d", &h, NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::SilentConceptLoss {
            branch_id,
            lost_concepts,
        }) => {
            assert_eq!(
                branch_id, reported_id,
                "the refusal names the report's branch id"
            );
            assert!(
                lost_concepts.is_empty(),
                "no concept was lost, so none is listed"
            );
        }
        other => panic!("expected SilentConceptLoss for a discarded winner, got {other:?}"),
    }
}

// By name, merged winner: a winner that reached Merged is refused with the lowercase
// status `merged`, the same text the by-id promotion gives, and the refusal leaves it Merged.
// The test runs the plan itself because the by-name call needs the run report.
#[test]
fn ck_r131_by_name_merged_winner_reports_merged_status() {
    let (mut coord, h) = coord_with_parent();
    let report = run_plan(&mut coord, h, "m", &[("g1", "gamma")]);
    let m = branch_of(&report, "m");
    r135_merge_first_row(&mut coord, h, m);

    let err = confirm_migration_promotion(&mut coord, &report, "m", &h, NOW).unwrap_err();
    match err {
        RecipeRunError::Recipe(RecipeError::UserConfirmationRequired { action }) => {
            assert_eq!(
                action,
                format!("promote branch {m} in terminal status merged")
            );
        }
        other => panic!("expected UserConfirmationRequired, got {other:?}"),
    }
    assert_eq!(
        coord.branch_handle_for(m).expect("tracked").status(),
        BranchStatus::Merged,
        "the refused winner stays Merged"
    );
}
