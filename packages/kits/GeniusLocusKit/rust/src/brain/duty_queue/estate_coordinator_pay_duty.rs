use super::{DutyDrainReport, DutyKind};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// The settle loop: enqueue and drain until the duty owes nothing, or a
    /// batch makes no progress and, for fact extraction, no retry is due
    /// within 120 s; a duty that is not debt-driven stops after any
    /// progress. Returns the settle's total report, as
    /// `pay_duty_until_settled_clocked` folds it. A stale handle (closed or
    /// never opened) fails with `EstateNotOpen`.
    pub fn pay_duty_until_settled(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64)
        -> Result<DutyDrainReport, GeniusLocusKitError> {
        self.pay_duty_until_settled_with(handle, kind, now_millis, |_| {})
    }

    /// The settle loop with a per-batch observer: `progress` sees every batch
    /// that ran, so a finisher can report each one. Returns the settle's
    /// total report. It is
    /// `pay_duty_until_settled_clocked` with no caller clock: the loop's
    /// instant starts at `now_millis` and advances by every wait it sleeps
    /// (lease waits and fact-extraction retry waits). A stale handle (closed
    /// or never opened) fails with `EstateNotOpen` before the loop starts.
    pub fn pay_duty_until_settled_with(
        &mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64,
        progress: impl FnMut(&DutyDrainReport),
    ) -> Result<DutyDrainReport, GeniusLocusKitError> {
        self.pay_duty_until_settled_clocked(handle, kind, now_millis, None, progress)
    }
}
