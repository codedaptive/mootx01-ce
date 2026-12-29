use super::*;

impl EstateCoordinator {
    pub(crate) fn prepare_subject_backfill_work(&self, handle: &EstateHandle, batch_limit: usize, now: i64)
        -> Result<SubjectBackfillWork, GeniusLocusKitError> {
        let estate = self.estate_for(handle)?.clone();
        self.duty_batch_ran(handle, crate::brain::duty_queue::DutyKind::SubjectBackfill);
        let Some(producer) = self.subject_producers.get(handle).cloned() else {
            return Err(GeniusLocusKitError::UnderlyingEstateFailure {
                reason: "subject_backfill_sweep: no subject producer registered — \
                         the rider lane is dark until a model registers; use the \
                         interactive backfill (missing_subject → setSubject)"
                    .to_string(),
            });
        };
        let waiting = SubjectBackfillWait::holds_or_clear(&self.subject_backfill_waits, handle, now);
        Ok(SubjectBackfillWork { estate, producer, batch_limit, waiting, now })
    }
}
