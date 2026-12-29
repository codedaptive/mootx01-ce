// codechi:test rit
//! The by-id promotion refuses a disqualified or discarded winner with
//! SilentConceptLoss; the verdict comes from the branch's state, not a caller claim.

use genius_locus_kit::branches::{BranchId, BranchStatus};
use uuid::Uuid;

use crate::error::{RecipeError, RecipeRunError};
use crate::migration_live::support::{all_frame, coord_with_parent, origin, plan, NOW};
use crate::migration_live::{confirm_migration_promotion_by_id, LiveRecipeSubstrate};
use crate::migration_orchestration::run_migration_benchmark;

// CK-LIVE-7: the run marks a disqualified plan's branch and leaves it Active. Naming
// that branch as the winner by id, with no disqualification claim, gives
// SilentConceptLoss (C-5). The by-id shape returns an empty lost_concepts vec, because
// ids carry no concept detail.
#[test]
fn ck_live7_by_id_disqualified_winner_is_silent_concept_loss() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha"), ("e3", "")]); // e3 dropped, so the plan is disqualified

    let report = {
        let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
        run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run")
    };
    assert_eq!(report.disqualified.len(), 1, "plan must be disqualified");

    let winner_id_str = report
        .plan_results
        .iter()
        .find(|p| p.name == "flat")
        .map(|p| p.branch_id.clone())
        .expect("flat plan result");
    let winner_bid: BranchId = Uuid::parse_str(&winner_id_str).expect("uuid");

    // The run alone marks the branch: it stays Active and carries the reason.
    {
        let branch = coord.branch_handle_for(winner_bid).expect("tracked");
        assert_eq!(branch.status(), BranchStatus::Active, "the run must not discard");
        assert!(branch.is_disqualified(), "the run must mark the disqualified branch");
    }

    // Winner named by id, with no disqualification claim.
    let err = confirm_migration_promotion_by_id(
        &mut coord,
        winner_bid,
        &[],
        &h,
        NOW,
    )
    .unwrap_err();

    match err {
        RecipeRunError::Recipe(RecipeError::SilentConceptLoss {
            branch_id,
            lost_concepts,
        }) => {
            // branch_id is the winner's UUID string; lost_concepts is empty
            // because the by-id path carries no concept detail.
            assert_eq!(branch_id, winner_id_str);
            assert!(
                lost_concepts.is_empty(),
                "by-id path carries no lost-concept detail; got: {lost_concepts:?}"
            );
        }
        other => panic!("expected SilentConceptLoss, got {other:?}"),
    }
    // The refusal leaves the branch Active and marked, and the parent unchanged.
    let branch = coord.branch_handle_for(winner_bid).expect("tracked");
    assert_eq!(branch.status(), BranchStatus::Active, "a refused winner stays Active");
    assert!(branch.is_disqualified(), "a refused winner stays marked");
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 0);
}

// CK-LIVE-7b: a branch discarded through any path, not only the benchmark run, is
// refused with SilentConceptLoss. The verdict comes from the branch's lifecycle
// state on the server, not from a caller claim.
#[test]
fn ck_live7b_by_id_discarded_via_any_path_is_still_concept_loss() {
    let (mut coord, h) = coord_with_parent();
    let bid = neuron_kit::branch_ops::derive_branch(&mut coord, "p", &h, NOW).expect("derive");
    coord.glk_discard_branch(bid, NOW).expect("discard");

    let err = confirm_migration_promotion_by_id(&mut coord, bid, &[], &h, NOW)
        .unwrap_err();

    match err {
        RecipeRunError::Recipe(RecipeError::SilentConceptLoss { branch_id, .. }) => {
            assert_eq!(branch_id, bid.to_string());
        }
        other => panic!("expected SilentConceptLoss for a discarded branch, got {other:?}"),
    }
}
