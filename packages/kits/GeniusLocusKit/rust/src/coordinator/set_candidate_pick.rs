//! `EstateCoordinator::set_candidate_pick`: Persist `pick` and install it, as `set_recall_effort`.

use super::*;

impl EstateCoordinator {
    /// Persist `pick` and install it, as `set_recall_effort`.
    pub fn set_candidate_pick(
        &mut self, pick: crate::recall_settings::CandidatePick, now_ms: i64,
    ) -> Result<crate::recall_settings::RecallSettings, crate::recall_settings::RecallSettingsError> {
        let handle = self.recall_settings_handle.ok_or(crate::recall_settings::RecallSettingsError::NotPersisted)?;
        let confirmed = crate::recall_settings::RecallSettings::write_candidate_pick(pick, &self.recall_settings_table(&handle)?, now_ms)?;
        self.recall_settings = confirmed;
        Ok(confirmed)
    }
}
