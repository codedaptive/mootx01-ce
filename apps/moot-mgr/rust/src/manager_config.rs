// manager_config.rs — moot-mgr configuration resolution.
//
// Configuration for the moot-mgr manager process: the stats-store path and the
// retention window/cadence. The store path resolves from the product settings
// file (`daemon.stats_store` in `<config-dir>/config.json`) with a computed
// default fallback. The retention window and cadence resolve from environment
// variables.
//
//   - Store path: `daemon.stats_store` in config.json (R6 (docs/reference/MOOT_MGR_SPEC.md)) overrides;
//     computed default `<configuration>/moot-mgr/stats.sqlite`. No env override.
//   - Retention window: env MOOT_MGR_RETENTION_SECONDS overrides; default 7 days.
//   - Retention cadence: env MOOT_MGR_RETENTION_CADENCE_SECONDS overrides;
//     default 1 hour.
//
// `ManagerConfig` is declared here; every other item, and each `impl` block, lives in its
// own file under `manager_config/`, re-exported so every item is reachable as
// `crate::manager_config::X`.

mod default_retention_cadence_secs;
mod default_retention_window_secs;
mod environment_map;
mod manager_config_constructors;
mod manager_config_private_paths;
mod retention_cadence_env_key;
mod retention_window_env_key;
mod store_file_name;
mod store_subdirectory;

pub use default_retention_cadence_secs::DEFAULT_RETENTION_CADENCE_SECS;
pub use default_retention_window_secs::DEFAULT_RETENTION_WINDOW_SECS;
pub(crate) use environment_map::environment_map;
pub use retention_cadence_env_key::RETENTION_CADENCE_ENV_KEY;
pub use retention_window_env_key::RETENTION_WINDOW_ENV_KEY;
pub use store_file_name::STORE_FILE_NAME;
pub use store_subdirectory::STORE_SUBDIRECTORY;

/// Resolved configuration for a `MootManager` instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerConfig {
    /// Filesystem path of the SQLite stats store the manager owns.
    pub store_path: String,
    /// Retention window in whole seconds.
    pub retention_window_secs: i64,
    /// Retention-loop cadence in whole seconds.
    pub retention_cadence_secs: i64,
}
