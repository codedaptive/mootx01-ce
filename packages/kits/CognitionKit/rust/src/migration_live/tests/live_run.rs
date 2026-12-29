// codechi:test rit
//! Live runs over an in-memory estate: a clean plan wins, a dropped concept
//! disqualifies the plan, and the caller's millisecond `now` reaches the stored rows.

use crate::migration_live::support::{all_frame, branch_of, coord_with_parent, origin, plan, NOW};
use crate::migration_live::{confirm_migration_promotion, LiveRecipeSubstrate};
use crate::migration_orchestration::run_migration_benchmark;

// CK-LIVE-1: a clean plan migrates every concept, loses none (C-13 clean), is
// ranked, and wins. GLK branch verbs and the NeuronKit benchmark drive the recipe
// end to end.
#[test]
fn ck_live1_clean_plan_runs_and_wins() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha"), ("e2", "beta")]);

    let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
    let report = run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run");

    assert_eq!(report.winner.as_deref(), Some("flat"), "clean plan wins");
    assert!(
        report.disqualified.is_empty(),
        "nothing lost ⇒ not disqualified"
    );
    assert_eq!(report.plan_results.len(), 1);
    let pr = &report.plan_results[0];
    assert!(pr.lost.is_empty(), "no concept lost");
    assert_eq!(pr.recall_overlap, 1.0, "every migrated concept recalled");
    assert_eq!(
        pr.mean_reciprocal_rank, 1.0,
        "content-matched queries must place each concept at rank 1 (MRR=1.0)"
    );
}

// CK-LIVE-2: an origin entry with empty content is never captured, so the plan's
// `lost` set is non-empty and C-13 disqualifies it. The live recipe enforces zero
// silent loss end to end.
#[test]
fn ck_live2_dropped_concept_disqualifies_the_plan() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[("e1", "alpha"), ("e2", "beta"), ("e3", "")]);

    let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
    let report = run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run");

    assert!(report.winner.is_none(), "a lossy plan cannot win");
    assert_eq!(report.disqualified.len(), 1);
    assert_eq!(report.disqualified[0].name, "flat");
    assert!(
        report.disqualified[0]
            .lost_concepts
            .contains(&"e3".to_string()),
        "the dropped concept is the C-13 loss: {:?}",
        report.disqualified[0].lost_concepts
    );
    assert!(report.plan_results[0].lost.contains(&"e3".to_string()));
}

// The caller's `now` is epoch milliseconds, and every live-path callee (branch
// derivation, branch capture, promote and discard) takes milliseconds, so stored
// stamps equal `now` unchanged. This holds in the branch after the run and in the
// parent after the confirmed promotion.
#[test]
fn ck_live_ms_now_reaches_branch_rows_unchanged() {
    let (mut coord, h) = coord_with_parent();
    let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
    let report = run_migration_benchmark(
        &mut sub,
        &[plan("flat")],
        &origin(&[("e1", "alpha"), ("e2", "beta")]),
        NOW,
    )
    .expect("run");
    let bid = branch_of(&report, "flat");

    let branch_rows = coord
        .branch_handle_for(bid)
        .expect("tracked")
        .recall_with(all_frame(), NOW);
    assert_eq!(branch_rows.len(), 2, "both origin rows captured in the branch");
    for d in &branch_rows {
        assert_eq!(d.filed_at, NOW, "branch row filed_at is the caller's ms");
        assert_eq!(d.event_time, NOW, "branch row event_time is the caller's ms");
    }

    confirm_migration_promotion(&mut coord, &report, "flat", &h, NOW).expect("promotion");
    let parent_rows = coord.recall(&h, all_frame(), NOW).unwrap();
    assert_eq!(parent_rows.len(), 2, "promotion copies both rows into the parent");
    for d in &parent_rows {
        assert_eq!(d.filed_at, NOW, "promoted row filed_at is the caller's ms");
        assert_eq!(d.event_time, NOW, "promoted row event_time is the caller's ms");
        // A seconds-for-milliseconds stamp would be below 10^11 (before 1973).
        assert!(d.filed_at >= 100_000_000_000, "promoted row is not filed in 1970");
    }
}
