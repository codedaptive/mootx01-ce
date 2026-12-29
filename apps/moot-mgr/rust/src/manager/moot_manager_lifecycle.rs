use std::sync::Arc;

use observer_sink::StatsStore;

use crate::manager_prefs::ManagerPrefs;
use crate::topology_default_view::TopologyDefaultView;

use super::{LatticeFdc, ManagerError, MootManager};

impl MootManager {
    /// Create a manager with the given configuration. Call `start()` before any
    /// other method.
    pub fn new(config: crate::manager_config::ManagerConfig) -> Self {
        Self::with_daemon_base(config, None)
    }

    /// Create a manager with an optional per-instance daemon base. `Some` is used
    /// verbatim, with no fallback on parse or request failure; `None` keeps
    /// `daemon_client::resolved_addr()` on each proxy call. Call `start()` before
    /// store-backed operations.
    pub fn with_daemon_base(
        config: crate::manager_config::ManagerConfig,
        daemon_base: Option<String>,
    ) -> Self {
        MootManager {
            config,
            daemon_base,
            store: None,
            retention_override_secs: None,
            topology_default_view: TopologyDefaultView::FALLBACK,
            last_retention_cutoff_epoch: 0.0,
            fdc: Arc::new(LatticeFdc),
        }
    }

    /// The resolved configuration (store path + retention window/cadence).
    pub fn config(&self) -> &crate::manager_config::ManagerConfig {
        &self.config
    }

    /// Restores the persisted retention override and topology default view from the
    /// prefs sidecar so both survive process restart. When the sidecar or a key is
    /// absent or unparseable, the configured retention window and the fallback view
    /// apply — the safe, expected behaviour on first start.
    pub fn start(&mut self) -> Result<(), ManagerError> {
        if let Some(parent) = std::path::Path::new(&self.config.store_path).parent() {
            std::fs::create_dir_all(parent).map_err(|e| ManagerError::Storage {
                reason: format!("create store parent dir failed: {e}"),
            })?;
            // Restrict the stats store directory to the owning user. SQLite WAL/SHM
            // files land here and must not be readable by other local users.
            // Best-effort: a chmod failure is logged but does not abort start() — the
            // directory was created and the store can still be opened.
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Err(e) = std::fs::set_permissions(
                    parent,
                    std::fs::Permissions::from_mode(0o700),
                ) {
                    eprintln!("moot-mgr: warning: could not chmod stats store dir to 0700: {e}");
                }
            }
        }
        let store = StatsStore::new(&self.config.store_path)?;
        store.open()?;
        self.store = Some(store);
        let prefs = ManagerPrefs::load(&ManagerPrefs::path_for(&self.config.store_path));
        self.retention_override_secs = prefs.retention_window;
        self.topology_default_view = TopologyDefaultView::resolve(prefs.topology_default_view.as_deref());
        Ok(())
    }

    /// Close the store cleanly. Idempotent.
    pub fn stop(&mut self) {
        if let Some(store) = &self.store {
            let _ = store.close();
        }
        self.store = None;
    }

    /// The opened stats store, for an in-process consumer (e.g. an integration
    /// test installing a sink against the manager's store).
    pub fn stats_store(&self) -> Result<&StatsStore, ManagerError> {
        self.require_store()
    }
    // MARK: - Internals

    pub(super) fn require_store(&self) -> Result<&StatsStore, ManagerError> {
        self.store.as_ref().ok_or(ManagerError::NotStarted)
    }
}
