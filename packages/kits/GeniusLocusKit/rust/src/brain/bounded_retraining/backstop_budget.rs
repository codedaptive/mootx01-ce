// brain/bounded_retraining/backstop_budget.rs — the backstops as one
// retraining budget.

use corpus_kit::RetrainingBudget;
use std::time::Instant;

use super::{LSA_RETRAINING_DOCUMENT_BACKSTOP, LSA_RETRAINING_TIME_BACKSTOP};

/// The backstops as one retraining budget, its deadline a day from now.
pub(crate) fn backstop_budget() -> RetrainingBudget {
    let deadline = Instant::now().checked_add(LSA_RETRAINING_TIME_BACKSTOP);
    RetrainingBudget::new(LSA_RETRAINING_DOCUMENT_BACKSTOP, 30, deadline)
}
