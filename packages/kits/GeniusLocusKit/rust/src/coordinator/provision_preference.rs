//! `EstateCoordinator::provision_preference`: Provision one USER-OWNED estate preference: the
//! preferences table's setting row named `key.as_str()`, `now_ms` stamping it.

use super::*;

impl EstateCoordinator {
    /// Provision one USER-OWNED estate preference: the preferences table's
    /// setting row named `key.as_str()`, `now_ms` stamping it.
    ///
    /// `value` must be in `key.allowed_values()`; values outside it are refused
    /// with `VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure)`. An
    /// absent key reads back as `key.default_value()`. The seeding capsules
    /// write the key explicitly (`"off"` for `FactExtraction`,
    /// GENIUSLOCUSKIT_SPEC I-27; `"on"` for the five I-28 switches) so it is
    /// physically present and a later default change cannot flip an estate
    /// already in use.
    pub fn provision_preference(
        &self,
        handle: &EstateHandle,
        key: EstatePreferenceKey,
        value: EstatePreferenceValue,
        now_ms: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if !key.allowed_values().contains(&value) {
            let allowed: Vec<&str> = key.allowed_values().iter().map(|v| v.as_str()).collect();
            return Err(VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionPreference".to_string(),
                reason: format!(
                    "value '{}' is not allowed for '{}'; allowed: {}",
                    value.as_str(), key.as_str(), allowed.join(", ")
                ),
            }));
        }
        let table = self.verb_preference_table(handle)?;
        // The value is a plain string — no JSON encoding needed.
        table
            .set_setting(key.as_str(), value.as_str(), now_ms)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionPreference".to_string(),
                reason: format!("provision_preference({}) write failed: {e}", key.as_str()),
            }))
    }
}
