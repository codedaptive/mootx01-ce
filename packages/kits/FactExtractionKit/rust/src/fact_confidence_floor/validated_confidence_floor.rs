use crate::FactExtractionError;

/// `value` when it is a usable floor: finite and in [0, 1], both ends
/// included. Anything else is `InvalidRequest`.
pub fn validated_confidence_floor(value: f64) -> Result<f64, FactExtractionError> {
    if value.is_finite() && (0.0..=1.0).contains(&value) {
        Ok(value)
    } else {
        Err(FactExtractionError::InvalidRequest("confidence floor must be a number in [0, 1]".into()))
    }
}
