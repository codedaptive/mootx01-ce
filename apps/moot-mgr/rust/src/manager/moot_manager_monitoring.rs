use super::{ManagerError, MootManager};

impl MootManager {
    // MARK: - Monitoring switch

    /// Set the global monitoring on/off switch. Writes the control flag row —
    /// this IS the broadcast (every consumer's sink reads the row).
    pub fn set_monitoring(&self, enabled: bool) -> Result<(), ManagerError> {
        Ok(self.require_store()?.set_monitoring_enabled(enabled)?)
    }

    /// Read the current global monitoring state.
    pub fn is_monitoring(&self) -> Result<bool, ManagerError> {
        Ok(self.require_store()?.is_monitoring_enabled()?)
    }
}
