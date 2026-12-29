//! `EstateCoordinator::recall_settings_table`.

use super::*;

impl EstateCoordinator {
    pub(super) fn recall_settings_table(
        &self, handle: &EstateHandle,
    ) -> Result<crate::estate_preference_table::EstatePreferenceTable, crate::recall_settings::RecallSettingsError> {
        self.preference_table(handle)
            .map_err(|error| crate::recall_settings::RecallSettingsError::Storage(error.to_string()))
    }
}
