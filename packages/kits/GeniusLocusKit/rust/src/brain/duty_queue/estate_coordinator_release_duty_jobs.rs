use super::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn release_duty_jobs(&self, handle: &EstateHandle, kind: DutyKind, jobs: &[queuekit::JobId]) -> Result<(), GeniusLocusKitError> {
        {
            let map = self.dreaming_queues.borrow();
            let Some((queue, _)) = map.get(handle) else {
                return Err(Self::duty_failure(kind, "queue entry missing after ensure_dreaming_queue".to_string()));
            };
            queue.release_jobs(jobs).map_err(|e| Self::duty_failure(kind, format!("release: {e}")))?;
        }
        self.duty_queued.borrow_mut().entry(*handle).or_default().insert(kind);
        Ok(())
    }
}
