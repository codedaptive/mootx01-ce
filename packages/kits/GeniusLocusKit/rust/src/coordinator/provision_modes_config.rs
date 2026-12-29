//! `EstateCoordinator::provision_modes_config`: Write the user-owned modes-preference config to the
//! estate's preferences table.

use super::*;

impl EstateCoordinator {
    /// Write the user-owned modes-preference config to the estate's
    /// preferences table.
    ///
    /// Stored as deterministic JSON in the `modes_config` setting row
    /// (`MODES_CONFIG_KEY`), `now_ms` stamping it. AriaMcpKit reads it
    /// once at session start and applies it to `ModeSessionState`. An absent key
    /// leaves `ModeSessionState` at its defaults (sticky_enabled=true,
    /// coaching_calls=25).
    pub fn provision_modes_config(
        &self,
        handle: &EstateHandle,
        config: &ModesManifest,
        now_ms: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let table = self.verb_preference_table(handle)?;
        let json = serde_json::to_string(config).map_err(|e| {
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionModesConfig".to_string(),
                reason: format!("modes_config encode failed: {e}"),
            })
        })?;
        table
            .set_setting(Self::MODES_CONFIG_KEY, &json, now_ms)
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "provisionModesConfig".to_string(),
                reason: format!("provision_modes_config write failed: {e}"),
            }))
    }
}
