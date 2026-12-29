use crate::manager_prefs::ManagerPrefs;

use super::{ManagerError, MootManager};

impl MootManager {
    // MARK: - Retention

    /// The retention window currently in effect: the runtime override if the
    /// control channel set one, else the configured default.
    pub fn effective_retention_window_secs(&self) -> i64 {
        self.retention_override_secs
            .unwrap_or(self.config.retention_window_secs)
    }

    /// Set the retention window at runtime (the gated `set retention` verb). A
    /// non-positive window is rejected.
    ///
    /// The new window takes effect on the next `run_retention` call. The override
    /// is persisted to the prefs sidecar, keeping its other keys, so it survives process
    /// restart. A write failure is logged to stderr but does not surface as an error —
    /// the in-process override applies immediately regardless of disk state.
    pub fn set_retention(&mut self, window_secs: i64) -> Result<(), ManagerError> {
        if window_secs <= 0 {
            return Err(ManagerError::InvalidRetention);
        }
        self.retention_override_secs = Some(window_secs);
        ManagerPrefs::update(&ManagerPrefs::path_for(&self.config.store_path), |prefs| {
            prefs.retention_window = Some(window_secs);
        });
        Ok(())
    }

    /// Run one retention pass: roll off samples older than the retention window.
    /// `cutoff = now - effective_window` (computed here, passed to the store's
    /// engine); deletes rows with `ts < cutoff` and every row in the year-9999
    /// clamp-ceiling second (`9999-12-31T23:59:59Z`); the total returned counts both.
    pub fn run_retention(&mut self, now_epoch: f64) -> Result<usize, ManagerError> {
        let window = self.effective_retention_window_secs() as f64;
        let cutoff = now_epoch - window;
        let store = self.require_store()?;
        let metrics_deleted = store.delete_metrics_before(cutoff, now_epoch)?;
        let events_deleted = store.delete_events_before(cutoff, now_epoch)?;
        self.last_retention_cutoff_epoch = cutoff;
        Ok(metrics_deleted + events_deleted)
    }
}
