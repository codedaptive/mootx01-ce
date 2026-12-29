//! `StatsStoreMonitoringControl`'s `MonitoringControl` impl: the reported flag read and the best-effort write.

use super::{MonitoringControl, StatsStoreMonitoringControl};

impl MonitoringControl for StatsStoreMonitoringControl {
    fn read(&self) -> Option<bool> {
        match self.store.is_monitoring_enabled() {
            Ok(enabled) => Some(enabled),
            Err(e) => {
                (self.report)(&format!("[moot_monitoring_status] monitoring flag read failed: {e:?}"));
                None
            }
        }
    }

    fn set(&self, enabled: bool) {
        // Best-effort — log on error but do not propagate.
        if let Err(e) = self.store.set_monitoring_enabled(enabled) {
            eprintln!("[moot_monitoring_status] set_monitoring_enabled failed: {e}");
        }
    }
}
