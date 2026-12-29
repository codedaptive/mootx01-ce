// codechi:test zit
//! Regression guard for content-filtered MRR scoring on a clean live run.

use crate::migration_live::support::{coord_with_parent, origin, plan, NOW};
use crate::migration_live::LiveRecipeSubstrate;
use crate::migration_orchestration::run_migration_benchmark;

// CK-REGRESS-1: multi-entry corpus, content-matched benchmark, MRR = 1.0.
//
// Guards the content-filter invariant. Frame `i` carries
// `[Unconfirmed, ContentMatches(entry_i.content)]`, so each query finds its target
// concept at rank 1 and MRR = 1.0 on a clean migration. Without the content filter,
// every query returns the whole unconfirmed set, so the expected id lands at a random
// position and MRR falls below 1.0. Overlap also falls when the branch holds
// unconfirmed drawers outside the corpus.
//
// Five entries make the regression visible. With five or more entries sharing one
// generic frame, the chance that every entry lands at rank 1 is negligible.
#[test]
fn ck_regress1_mrr_is_1_on_five_entry_clean_migration() {
    let (mut coord, h) = coord_with_parent();
    let plans = vec![plan("flat")];
    let origin = origin(&[
        ("r1", "the quick brown fox"),
        ("r2", "jumped over the lazy dog"),
        ("r3", "sphinx of black quartz"),
        ("r4", "pack my box with five"),
        ("r5", "dozen liquor jugs"),
    ]);

    let mut sub = LiveRecipeSubstrate::new(&mut coord, h, NOW);
    let report = run_migration_benchmark(&mut sub, &plans, &origin, NOW).expect("run");

    assert_eq!(report.winner.as_deref(), Some("flat"), "clean 5-entry plan wins");
    assert!(report.disqualified.is_empty(), "no concepts lost");
    let pr = &report.plan_results[0];
    assert!(pr.lost.is_empty(), "lost set must be empty");
    // Each concept sits at rank 1 in its own query, so both metrics are 1.0.
    assert_eq!(
        pr.recall_overlap, 1.0,
        "overlap must be 1.0 on a clean 5-entry migration"
    );
    assert_eq!(
        pr.mean_reciprocal_rank, 1.0,
        "MRR must be 1.0: regression guard for PAR-MCP-6 (content-matched queries)"
    );
}
