// retraining_budget.rs: `RetrainingBudget`, the document, sweep and time bound of a retrain.

use super::RetrainingSkipReason;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct RetrainingBudget {
    pub max_documents: usize,
    pub max_sweeps: usize,
    pub deadline: Option<Instant>,
    cancelled: Arc<AtomicBool>,
}

impl RetrainingBudget {
    pub fn new(max_documents: usize, max_sweeps: usize, deadline: Option<Instant>) -> Self {
        Self { max_documents: max_documents.max(1), max_sweeps: max_sweeps.max(1), deadline, cancelled: Arc::new(AtomicBool::new(false)) }
    }
    pub fn unbounded() -> Self { Self::new(usize::MAX, usize::MAX, None) }
    pub fn cancel(&self) { self.cancelled.store(true, Ordering::Release); }
    pub fn cancellation_reason(&self) -> Option<RetrainingSkipReason> {
        if self.cancelled.load(Ordering::Acquire) { return Some(RetrainingSkipReason::Cancelled); }
        if self.deadline.is_some_and(|deadline| Instant::now() >= deadline) { return Some(RetrainingSkipReason::DeadlineExceeded); }
        None
    }
}
