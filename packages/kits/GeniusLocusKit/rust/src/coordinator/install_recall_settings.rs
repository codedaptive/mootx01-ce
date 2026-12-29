//! `EstateCoordinator::install_recall_settings`: Read the settings of the estate `handle` names and
//! install them; that estate is where `set_recall_effort` / `set_candidate_pick` write from then
//! on.

use super::*;

impl EstateCoordinator {
    /// Read the settings of the estate `handle` names and install them; that
    /// estate is where `set_recall_effort` / `set_candidate_pick` write from
    /// then on. A refused row leaves the settings unset (low, score) and is
    /// returned so the host reports it.
    pub fn install_recall_settings(
        &mut self, handle: &EstateHandle,
    ) -> Result<(), crate::recall_settings::RecallSettingsError> {
        let table = self.preference_table(handle)
            .map_err(|error| crate::recall_settings::RecallSettingsError::Storage(error.to_string()))?;
        self.recall_settings_handle = Some(*handle);
        match crate::recall_settings::RecallSettings::read(&table) {
            Ok(settings) => {
                self.recall_settings = settings;
                Ok(())
            }
            Err(error) => {
                self.recall_settings = crate::recall_settings::RecallSettings::UNSET;
                Err(error)
            }
        }
    }
}
