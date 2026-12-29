//! `EstateCoordinator::hydrate_with_sensitivity_count`: Hydrate the exact candidate IDs through
//! LocusKit's counted gate.

use super::*;

impl EstateCoordinator {
    /// Hydrate the exact candidate IDs through LocusKit's counted gate.
    /// Only admitted drawers and the sensitivity-only count cross this API.
    pub fn hydrate_with_sensitivity_count(
        &self, handle: &EstateHandle, ids: &[String], frame: &RecallFrame,
    ) -> Result<GLKHydrationResult, VerbDispatchError> {
        let result = self.estate_for_verb(handle)?
            .hydrate_with_sensitivity_count(ids, frame)
            .map_err(|e| VerbDispatchError::from(remap("hydrate", "", e)))?;
        Ok(GLKHydrationResult { drawers: result.rows, withheld_by_sensitivity: result.withheld_by_sensitivity })
    }
}
