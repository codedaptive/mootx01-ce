//! `EstateCoordinator::set_recall_effort`: Persist `effort` and install it on the running
//! coordinator, then return the settings read back from the rows.

use super::*;

impl EstateCoordinator {
    /// Persist `effort` and install it on the running coordinator, then return
    /// the settings read back from the rows. `now_ms` stamps the row.
    /// `NotPersisted` when no estate was installed or the installed estate was
    /// closed; the other row's refusal
    /// (nothing written) or the storage error otherwise; on an error the
    /// settings are unchanged.
    pub fn set_recall_effort(
        &mut self, effort: corpus_kit::encoder::CrossEncoderEffort, now_ms: i64,
    ) -> Result<crate::recall_settings::RecallSettings, crate::recall_settings::RecallSettingsError> {
        let handle = self.recall_settings_handle.ok_or(crate::recall_settings::RecallSettingsError::NotPersisted)?;
        let confirmed = crate::recall_settings::RecallSettings::write_effort(effort, &self.recall_settings_table(&handle)?, now_ms)?;
        self.recall_settings = confirmed;
        Ok(confirmed)
    }
}
