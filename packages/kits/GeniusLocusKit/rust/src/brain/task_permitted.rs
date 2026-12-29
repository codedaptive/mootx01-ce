//! Whether a preferred-worker task's work may run on an estate.

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// The fact-extraction task asks the fact-extraction gate
    /// (`fact_extraction_permitted`); every other task reads its
    /// `feature_preference.<taskId>` row. Either way a stale handle fails
    /// with `EstateNotOpen` from the registry lookup.
    pub(crate) fn task_permitted(&self, handle: &EstateHandle, task_id: &str) -> Result<bool, GeniusLocusKitError> {
        if task_id == "fact-extraction" {
            return self.fact_extraction_permitted(handle);
        }
        self.feature_enabled(handle, task_id)
    }
}
