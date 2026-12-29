use super::*;

impl EstateCoordinator {
    pub(crate) fn commit_subject_backfill(&self, handle: &EstateHandle,
        ran: Result<SubjectBackfillReport, SubjectBackfillStop>, now: i64) -> Result<SubjectBackfillReport, GeniusLocusKitError> {
        ran.map_err(|stop| match stop {
            SubjectBackfillStop::Failed(error) => error,
            SubjectBackfillStop::Unavailable(reason) => {
                self.subject_backfill_waits.borrow_mut().insert(*handle, SubjectBackfillWait::after_unavailable(now, &reason));
                GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("subject producer: unavailable: {reason}") }
            }
        })
    }
}
