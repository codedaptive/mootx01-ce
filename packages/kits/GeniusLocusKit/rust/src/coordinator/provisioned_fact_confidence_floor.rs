//! `EstateCoordinator::provisioned_fact_confidence_floor`: The estate's fact confidence floor, or
//! `DEFAULT_CONFIDENCE_FLOOR` (0) when none is set.

use super::*;

impl EstateCoordinator {
    /// The estate's fact confidence floor, or `DEFAULT_CONFIDENCE_FLOOR` (0)
    /// when none is set. Fail-quiet like `provisioned_preference`: an
    /// unreadable key, a value that does not parse, or one outside [0, 1]
    /// reads as the default.
    pub fn provisioned_fact_confidence_floor(&self, handle: &EstateHandle) -> Result<f64, VerbDispatchError> {
        Ok(self.stored_fact_confidence_floor(handle)?.unwrap_or(fact_extraction_kit::DEFAULT_CONFIDENCE_FLOOR))
    }
}
