//! `EstateCoordinator::persisted_recall_settings`: The settings the installed estate's rows hold
//! now, which a command run since serve start may have changed: `None` when no estate is installed
//! or the installed estate was closed.

use super::*;

impl EstateCoordinator {
    /// The settings the installed estate's rows hold now, which a command run
    /// since serve start may have changed: `None` when no estate is installed or
    /// the installed estate was closed.
    pub fn persisted_recall_settings(
        &self,
    ) -> Result<Option<crate::recall_settings::RecallSettings>, crate::recall_settings::RecallSettingsError> {
        match &self.recall_settings_handle {
            None => Ok(None),
            Some(handle) => crate::recall_settings::RecallSettings::read(&self.recall_settings_table(handle)?).map(Some),
        }
    }
}
