// codechi:test rit
//! The hooks a host uses to run a basis retrain outside `reindex_corpus`.

use corpus_kit::RetrainingBudget;
use genius_locus_kit::EstateCoordinator;

/// `retraining_budget` answers the backstops (ten million documents, thirty
/// sweeps, a deadline) until the test seam overrides it, then the override.
#[test]
fn retraining_budget() {
    // (case, override, max_documents, max_sweeps, has_deadline).
    // `RetrainingBudget::new` raises a zero document limit to 1.
    let rows: [(&str, Option<RetrainingBudget>, usize, usize, bool); 2] = [
        ("no override answers the backstops", None, 10_000_000, 30, true),
        ("an override answers itself", Some(RetrainingBudget::new(0, usize::MAX, None)), 1, usize::MAX, false),
    ];
    let mut failures = Vec::new();
    for (case, budget_override, max_documents, max_sweeps, has_deadline) in rows {
        let coord = EstateCoordinator::new();
        coord.set_retraining_budget_override(budget_override);
        let budget = coord.retraining_budget();
        let got = (budget.max_documents, budget.max_sweeps, budget.deadline.is_some());
        if got != (max_documents, max_sweeps, has_deadline) {
            failures.push(format!("{case}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "retraining_budget rows failed: {failures:?}");
}
