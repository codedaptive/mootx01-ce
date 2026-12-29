use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::stall::Stall;
use super::{GateLivenessFailure, GateLivenessMonitor};

impl GateLivenessMonitor {
    pub const DEFAULT_BOUND: Duration = Duration::from_secs(900);

    pub fn new(
        bound: Duration,
        now: Arc<dyn Fn() -> Instant + Send + Sync>,
        report: Arc<dyn Fn(GateLivenessFailure) + Send + Sync>,
    ) -> Arc<Self> {
        Arc::new(Self { bound, now, report, stall: Mutex::new(None) })
    }

    pub fn bound(&self) -> Duration {
        self.bound
    }

    pub fn gate_shed(&self, max_concurrent: usize, max_queued: usize) {
        let instant = (self.now)();
        let stalled_for = {
            let mut stall = self.stall.lock().unwrap_or_else(PoisonError::into_inner);
            match stall.as_mut() {
                None => {
                    *stall = Some(Stall { start: instant, reported: false });
                    None
                }
                Some(open) => {
                    let elapsed = instant.saturating_duration_since(open.start);
                    let due = !open.reported && elapsed >= self.bound;
                    open.reported |= due;
                    due.then_some(elapsed)
                }
            }
        };
        if let Some(stalled_for) = stalled_for {
            (self.report)(GateLivenessFailure { bound: self.bound, stalled_for, max_concurrent, max_queued });
        }
    }

    pub fn gate_admitted(&self) {
        self.close_stall();
    }

    pub fn request_completed(&self) {
        self.close_stall();
    }

    fn close_stall(&self) {
        *self.stall.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}
