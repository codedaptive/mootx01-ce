//! `EstateCoordinator::stamp_fdc_recalculation_floor`: Stamp only the FDC estate-wide recalculation
//! floor.

use super::*;

impl EstateCoordinator {
    /// Stamp only the FDC estate-wide recalculation floor. This typed seam
    /// owns the literal key and cannot be used as a universal metadata broker.
    pub fn stamp_fdc_recalculation_floor(
        &self,
        handle: &EstateHandle,
        value: &str,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        estate
            .set_meta("aria.fdc.recalced_data_version", value)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "stampFDCRecalculationFloor".to_string(),
                reason: e.to_string(),
            }))
    }
}
