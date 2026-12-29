use std::sync::Arc;

use super::{ConcurrencyGate, GateLivenessMonitor};

impl ConcurrencyGate {
    pub fn install_liveness_monitor(&self, monitor: Arc<GateLivenessMonitor>) -> bool {
        self.liveness.set(monitor).is_ok()
    }

    pub fn liveness_monitor(&self) -> Option<&Arc<GateLivenessMonitor>> {
        self.liveness.get()
    }
}
