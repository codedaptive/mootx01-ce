//! `EstateCoordinator::provisioned_preference`: Read back one USER-OWNED estate preference, or
//! `key.default_value()` when the estate carries none.

use super::*;

impl EstateCoordinator {
    /// Read back one USER-OWNED estate preference, or `key.default_value()` when
    /// the estate carries none.
    ///
    /// Absent key, unrecognised string, value outside `key.allowed_values()`, or
    /// storage error each return `key.default_value()` (fail-quiet). For the five
    /// I-28 switches the default is `On`, for `FactExtraction` and the two chest
    /// switches `Off`, for `FactExtractor` `Nuextract`. Use `provision_preference`
    /// to write.
    pub fn provisioned_preference(
        &self,
        handle: &EstateHandle,
        key: EstatePreferenceKey,
    ) -> Result<EstatePreferenceValue, VerbDispatchError> {
        let table = self.verb_preference_table(handle)?;
        Ok(table
            .setting(key.as_str())
            .ok()
            .flatten()
            .and_then(|s| EstatePreferenceValue::from_str(&s))
            .filter(|&v| key.allowed_values().contains(&v))
            .unwrap_or_else(|| key.default_value()))
    }
}
