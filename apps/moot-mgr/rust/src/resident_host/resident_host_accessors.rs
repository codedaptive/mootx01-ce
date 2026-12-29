use std::sync::{Arc, Mutex};

use crate::estate_admin::EstateAdmin;
use crate::manager::{ManagerError, MootManager};

use super::ResidentHost;

impl ResidentHost {
    /// The HTTP port actually bound (resolves an OS-assigned port when 0 was
    /// given).
    pub fn bound_http_port(&self) -> u16 {
        self.api
            .as_ref()
            .map(|a| a.bound_port())
            .unwrap_or(self.config.http_port)
    }

    /// The owned manager, for in-process consumers/tests.
    pub fn manager_handle(&self) -> Arc<Mutex<MootManager>> {
        Arc::clone(&self.manager)
    }

    /// The owned admin engine, returned as a handle for in-process consumers.
    /// Production `start()` gives the same `Arc` to the HTTP read API; no
    /// production code calls this accessor, and its callers are tests.
    pub fn admin_handle(&self) -> Arc<Mutex<EstateAdmin>> {
        Arc::clone(&self.admin)
    }

    /// Run one retention pass with the caller-supplied clock. The binary's main-thread
    /// loop (`main.rs`) calls this every `retention_cadence_secs`. The loop owns the
    /// clock boundary (determinism applies to the store engines, which receive the
    /// computed cutoff; the host starts no retention timer of its own, only the read API's
    /// lane keep-alive).
    pub fn run_retention_tick(&self, now_epoch: f64) -> Result<usize, ManagerError> {
        self.manager.lock().unwrap().run_retention(now_epoch)
    }

    /// The retention cadence in seconds (how often the binary's loop should tick).
    pub fn retention_cadence_secs(&self) -> i64 {
        self.config.manager.retention_cadence_secs
    }
}
