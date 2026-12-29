// retraining_skip_reason.rs: `RetrainingSkipReason`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetrainingSkipReason { DocumentLimit { actual: usize, limit: usize }, Cancelled, DeadlineExceeded }
