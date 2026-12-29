//! `EstateCoordinator::recall_settings`: The recall settings in force (`RecallSettings::UNSET`
//! until a host installs or sets them, and again after `close` of the estate whose settings are
//! installed).

use super::*;

impl EstateCoordinator {
    /// The recall settings in force (`RecallSettings::UNSET` until a host
    /// installs or sets them, and again after `close` of the estate whose
    /// settings are installed).
    pub fn recall_settings(&self) -> crate::recall_settings::RecallSettings {
        self.recall_settings
    }
}
