use super::FactExtractionWorkStatus;
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};

impl EstateCoordinator {
    pub fn fact_extraction_work_status(&self, handle: &EstateHandle, now: i64)
        -> Result<FactExtractionWorkStatus, GeniusLocusKitError> {
        Ok(self.fact_extraction_work_status_until(handle, now, &|| true)?.unwrap_or_default())
    }
}
