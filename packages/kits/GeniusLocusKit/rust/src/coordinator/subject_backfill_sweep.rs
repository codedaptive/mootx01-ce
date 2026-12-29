use super::*;

impl EstateCoordinator {
    /// Runs one bounded subject-backfill sweep of up to `batch_limit` debt rows (eventTime-then-id order): a closed handle is refused with `EstateNotOpen` and one with no registered producer is refused; a zero report with the current debt during the lane's wait after an `Unavailable` answer (`now`, epoch millis).
    pub fn subject_backfill_sweep(
        &self,
        handle: &EstateHandle,
        batch_limit: usize,
        now: i64,
    ) -> Result<SubjectBackfillReport, GeniusLocusKitError> {
        let work = self.prepare_subject_backfill_work(handle, batch_limit, now)?;
        self.commit_subject_backfill(handle, run_subject_backfill_model(&work, None), now)
    }
}
