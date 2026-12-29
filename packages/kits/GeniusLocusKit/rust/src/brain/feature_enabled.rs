//! Whether an estate's `feature_preference.<taskId>` row is enabled, read
//! after the handle is resolved through the registry.

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// The `enabled` flag of the estate's `feature_preference.<task_id>` row.
    /// An absent row reads as `FeaturePreference::absent`: disabled for
    /// fact extraction, enabled for every other task. The handle is resolved
    /// in the registry before the row is read, so a stale handle fails with
    /// `EstateNotOpen` (spec B-2), as Swift's `featurePreference` does. Only
    /// that is checked, so a quiesced or draining estate still answers, as in
    /// Swift; the row is read here, not through `feature_preference`, which
    /// refuses a quiesced estate for the writes that call it. A failed row
    /// read or decode is `UnderlyingEstateFailure`.
    pub(crate) fn feature_enabled(&self, handle: &EstateHandle, task_id: &str) -> Result<bool, GeniusLocusKitError> {
        self.estate_for(handle)?;
        Self::feature_preference_row(&self.preference_table(handle)?, task_id)
            .map(|preference| preference.enabled)
            .map_err(|reason| GeniusLocusKitError::UnderlyingEstateFailure { reason })
    }
}
