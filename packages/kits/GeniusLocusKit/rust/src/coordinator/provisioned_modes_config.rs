//! `EstateCoordinator::provisioned_modes_config`: Read back the modes-preference config from the
//! preferences table, or `ModesManifest::default()` when the estate carries none
//! (sticky_enabled=true, coaching_calls=25).

use super::*;

impl EstateCoordinator {
    /// Read back the modes-preference config from the preferences table, or
    /// `ModesManifest::default()` when the estate carries none
    /// (sticky_enabled=true, coaching_calls=25). Malformed JSON or an
    /// unreadable row also returns the default.
    pub fn provisioned_modes_config(
        &self,
        handle: &EstateHandle,
    ) -> Result<ModesManifest, VerbDispatchError> {
        let table = self.verb_preference_table(handle)?;
        Ok(table
            .setting(Self::MODES_CONFIG_KEY)
            .ok()
            .flatten()
            .and_then(|json| serde_json::from_str::<ModesManifest>(&json).ok())
            .unwrap_or_default())
    }
}
