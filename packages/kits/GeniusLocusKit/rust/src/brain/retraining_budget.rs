//! retraining_budget.rs — the budget an estate's basis retrain runs under,
//! and the test seam that replaces it.

use corpus_kit::RetrainingBudget;

use crate::brain::bounded_retraining::backstop_budget;
use crate::coordinator::EstateCoordinator;

impl EstateCoordinator {
    /// Replace the backstops `reindex_corpus` retrains under with `budget`
    /// (`None` restores them), for every estate this coordinator serves, a
    /// test seam: a small corpus can reach a budget and keep its serving basis.
    #[cfg(any(test, feature = "test-seams"))]
    pub fn set_retraining_budget_override(&self, budget: Option<RetrainingBudget>) {
        *self.retraining_budget_override.borrow_mut() = budget;
    }

    /// The budget `reindex_corpus` retrains under: the test seam's override,
    /// else the backstops. Public for a host that runs the retrain outside
    /// `reindex_corpus` (NeuronKit's governor, for one), which passes it to
    /// `bounded_retraining::reindex_with_budget_reporting`.
    pub fn retraining_budget(&self) -> RetrainingBudget {
        self.retraining_budget_override.borrow().clone().unwrap_or_else(backstop_budget)
    }
}
