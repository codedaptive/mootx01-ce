//! `EstateCoordinator::provision_fact_confidence_floor`: Set the estate-wide fact confidence floor
//! (contract 2.0.0 C17): an extracted fact whose confidence is below it is not stored.

use super::*;

impl EstateCoordinator {
    /// Set the estate-wide fact confidence floor (contract 2.0.0 C17): an
    /// extracted fact whose confidence is below it is not stored. Stored as
    /// `fact_confidence_floor_text(floor)` in the preferences table's
    /// `fact_confidence_floor` setting row, `now_ms` stamping it. A value that
    /// is not a finite number in [0, 1] is refused with
    /// `VerbError::UnderlyingEstateFailure`, as `provision_preference` refuses
    /// a disallowed value.
    pub fn provision_fact_confidence_floor(&self, handle: &EstateHandle, floor: f64, now_ms: i64) -> Result<(), VerbDispatchError> {
        if fact_extraction_kit::validated_confidence_floor(floor).is_err() {
            return Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionFactConfidenceFloor".to_string(),
                reason: format!("value '{floor}' is not a number in [0, 1]"),
            }));
        }
        let table = self.verb_preference_table(handle)?;
        table
            .set_setting(crate::FACT_CONFIDENCE_FLOOR_KEY, &crate::fact_confidence_floor_text(floor), now_ms)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionFactConfidenceFloor".to_string(),
                reason: format!("write failed: {e}"),
            }))
    }
}
