// codechi:test rit
//! The by-id promotion (`confirm_migration_promotion_by_id`) promotes the winner, and
//! reports an untracked discard id as Unknown without failing the promotion.

use genius_locus_kit::branches::BranchId;
use uuid::Uuid;

use crate::migration_live::support::{all_frame, branch_of, coord_with_parent, origin, plan, NOW};
use crate::migration_live::{
    confirm_migration_promotion_by_id, LiveRecipeSubstrate, MigrationDiscardOutcome,
    MigrationDiscardStatus,
};
use crate::migration_orchestration::run_migration_benchmark;

// CK-LIVE-6: the by-id overload promotes the winner, and the promoted rows appear
// in the parent estate.
#[test]
fn ck_live6_by_id_success_promotes_winner_into_parent() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha"), ("e2", "beta")]);

    let report = {
        let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
        run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run")
    };
    assert_eq!(report.winner.as_deref(), Some("flat"));

    let winner_id_str = report
        .plan_results
        .iter()
        .find(|p| p.name == "flat")
        .map(|p| p.branch_id.clone())
        .expect("flat plan result");
    let winner_bid: BranchId = Uuid::parse_str(&winner_id_str).expect("uuid");

    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 0);

    confirm_migration_promotion_by_id(
        &mut coord,
        winner_bid,
        &[], // no other branches to discard
        &h,
        NOW,
    )
    .expect("by-id promote");

    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 2);
}

// CK-LIVE-9: a bogus id in discard_branch_ids is not an error. The outcome list
// reports it as Unknown, the winner is still promoted, and the call returns Ok.
#[test]
fn ck_live9_by_id_bogus_discard_id_reports_unknown() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha")]);

    let report = {
        let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
        run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run")
    };

    let winner_bid = branch_of(&report, "flat");
    let bogus_bid = Uuid::new_v4(); // not tracked by coordinator

    let outcomes = confirm_migration_promotion_by_id(
        &mut coord,
        winner_bid,
        &[bogus_bid],
        &h,
        NOW,
    )
    .expect("a bogus discard id must not fail the promotion");

    assert_eq!(
        outcomes,
        vec![MigrationDiscardOutcome {
            branch_id: bogus_bid,
            status: MigrationDiscardStatus::Unknown,
        }]
    );
    assert_eq!(coord.recall(&h, all_frame(), NOW).unwrap().len(), 1);
}
