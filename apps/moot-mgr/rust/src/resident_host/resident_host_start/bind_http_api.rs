use std::sync::Arc;

use crate::http_read_api::HttpReadApi;
use crate::manager::ManagerError;

use crate::resident_host::{ResidentHost, HUNT_RANGE};

impl ResidentHost {
    /// Bind and start the HTTP read-API. An explicitly requested port is the only
    /// candidate; the built-in default tries `http_port` and up to `HUNT_RANGE` ports
    /// above it, retrying the bind on each (no probe race). On success the bound port
    /// is stored in `config.http_port` (with one stderr line when the hunt moved it);
    /// when no candidate binds, the last bind error is returned.
    pub(super) fn bind_http_api(&mut self) -> Result<Arc<HttpReadApi>, ManagerError> {
        let candidates: Vec<u16> = if self.config.http_port_explicit {
            vec![self.config.http_port]
        } else {
            (0..=HUNT_RANGE)
                .map(|i| self.config.http_port.saturating_add(i))
                .collect()
        };
        let mut last_err: Option<String> = None;
        for port in candidates {
            // When an explicit cap override is present (test/embedded use only),
            // bypass the env-var read in `HttpReadApi::new` by using the
            // `new_with_cap` constructor. Production hosts always use `new`
            // (env-var / default path). This avoids env-var mutation in tests.
            let api = Arc::new(match self.config.http_max_connections {
                Some(cap) => HttpReadApi::new_with_cap(
                    Arc::clone(&self.manager),
                    Arc::clone(&self.admin),
                    port,
                    self.config.control_token.clone(),
                    self.start_instant_epoch,
                    cap,
                ),
                None => HttpReadApi::new(
                    Arc::clone(&self.manager),
                    Arc::clone(&self.admin),
                    port,
                    self.config.control_token.clone(),
                    self.start_instant_epoch,
                ),
            });
            match api.clone().start() {
                Ok(()) => {
                    if port != self.config.http_port {
                        eprintln!(
                            "moot-mgr: port {} busy; hunted to {port}",
                            self.config.http_port
                        );
                    }
                    self.config.http_port = port;
                    return Ok(api);
                }
                Err(e) => last_err = Some(format!("{e}")),
            }
        }
        Err(ManagerError::Storage {
            reason: format!(
                "HTTP read-API bind failed: {}",
                last_err.unwrap_or_else(|| "no bindable port".into())
            ),
        })
    }
}
