use super::DutyKind;
use crate::brain::calm_schedule::backoff_wait_millis;
use crate::brain::duty_census::DutyCalm;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Record a batch of `kind` that claimed jobs: one that paid clears the calm entry; one that paid nothing keeps
    /// the estate as it is now and, while debt remains, backs off one more pass. A closed handle gets nothing.
    pub(crate) fn settle_duty_calm(&self, handle: &EstateHandle, kind: DutyKind, units_paid: usize, remaining: usize, now_millis: i64)
        -> Result<(), GeniusLocusKitError> {
        if self.estate_for(handle).is_err() {
            return Ok(());
        }
        if units_paid > 0 {
            if let Some(census) = self.duty_census.borrow_mut().get_mut(handle) {
                census.calm.remove(&kind);
            }
            return Ok(());
        }
        self.fold_duty_census(handle, now_millis)?;
        let settled_counter = self.duty_fact_change_counter(handle)?;
        let mut map = self.duty_census.borrow_mut();
        let census = map.entry(*handle).or_default();
        let no_progress_passes = if remaining > 0 { census.calm.get(&kind).map_or(0, |calm| calm.no_progress_passes) + 1 } else { 0 };
        let next_attempt_at_millis = (remaining > 0).then(|| now_millis + backoff_wait_millis(no_progress_passes));
        census.calm.insert(kind, DutyCalm { settled_cursor: census.cursor, settled_counter, no_progress_passes, next_attempt_at_millis });
        Ok(())
    }
}
