use super::FactExtractionWorkStatus;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Test seam: the fact extraction work status, or `None` when `should_continue` returns false during the count.
    pub fn fact_extraction_work_status_until_for_testing(
        &self,
        handle: &EstateHandle,
        now: i64,
        should_continue: &dyn Fn() -> bool,
    ) -> Result<Option<FactExtractionWorkStatus>, GeniusLocusKitError> {
        self.fact_extraction_work_status_until(handle, now, should_continue)
    }
}
