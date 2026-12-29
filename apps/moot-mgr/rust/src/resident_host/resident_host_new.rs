use std::sync::{Arc, Mutex};

use crate::estate_admin::EstateAdmin;
use crate::manager::MootManager;

use super::{ResidentHost, ResidentHostConfig};

impl ResidentHost {
    /// Create a resident host. `start_instant_epoch` is the host start time
    /// (uptime base) in epoch seconds — injected so uptime is deterministic in
    /// tests.
    pub fn new(config: ResidentHostConfig, start_instant_epoch: f64) -> Self {
        let manager = Arc::new(Mutex::new(MootManager::with_daemon_base(
            config.manager.clone(),
            config.daemon_base.clone(),
        )));
        // The admin engine reads the same posture source and names the same key backup
        // as the start, so a create and a start settle one key in one place.
        let admin = Arc::new(Mutex::new(
            EstateAdmin::new(config.estates_directory.clone(), config.identity_folder.clone())
                .with_posture_source(config.posture_source)
                .with_install_key_backup_choice(config.install_key_backup.clone()),
        ));
        ResidentHost {
            config,
            manager,
            admin,
            start_instant_epoch,
            api: None,
            control: None,
            wrote_port_file: false,
        }
    }

    /// Test-only constructor: same as `new` but with an explicit HTTP connection
    /// cap, bypassing the env-var read. Allows integration tests to exercise the
    /// shed path without mutating global process environment (which would affect
    /// tests running in parallel in the same process).
    #[doc(hidden)]
    pub fn new_with_http_cap(
        mut config: ResidentHostConfig,
        start_instant_epoch: f64,
        max_connections: usize,
    ) -> Self {
        config.http_max_connections = Some(max_connections);
        Self::new(config, start_instant_epoch)
    }
}
