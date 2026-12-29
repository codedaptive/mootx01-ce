// retraining_outcome.rs: `RetrainingOutcome`.

use super::RetrainingSkipReason;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrainingOutcome { Completed, Skipped(RetrainingSkipReason) }
