use super::DutyKind;
use crate::brain::calm_schedule::FACT_CHANGE_COUNTER_KEY;
use crate::brain::duty_census::DutyCalm;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// The estate's fact-change counter; 0 when it was never written or does not parse.
    pub(crate) fn duty_fact_change_counter(&self, handle: &EstateHandle) -> Result<i64, GeniusLocusKitError> {
        let stored = self.estate_for(handle)?.meta(FACT_CHANGE_COUNTER_KEY).map_err(|e|
            GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("fact change counter: {e}") })?;
        Ok(stored.and_then(|text| text.parse().ok()).unwrap_or(0))
    }

    /// Whether `kind` may be queued at `now_millis`: no calm entry, the estate changed since it (the entry is
    /// dropped), or its back-off has run out. Reads one audit event and the counter; never counts or folds.
    pub(crate) fn duty_calm_allows_queue(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<bool, GeniusLocusKitError> {
        let Some(calm) = self.duty_census.borrow().get(handle).and_then(|census| census.calm.get(&kind).cloned()) else {
            return Ok(true);
        };
        if self.duty_calm_changed(handle, &calm)? {
            if let Some(census) = self.duty_census.borrow_mut().get_mut(handle) {
                census.calm.remove(&kind);
            }
            return Ok(true);
        }
        Ok(calm.next_attempt_at_millis.is_some_and(|at| now_millis >= at))
    }

    fn duty_calm_changed(&self, handle: &EstateHandle, calm: &DutyCalm) -> Result<bool, GeniusLocusKitError> {
        if self.duty_fact_change_counter(handle)? != calm.settled_counter {
            return Ok(true);
        }
        let Some(cursor) = calm.settled_cursor else { return Ok(true) };
        let events = self.estate_for(handle)?.audit_events(Some(cursor), 1).map_err(|e|
            GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("duty calm: audit read: {e}") })?;
        Ok(!events.is_empty())
    }
}
