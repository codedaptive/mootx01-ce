// The scratch store, started managers and fixed clock the `manager_tests` pieces share.

use moot_mgr::manager::MootManager;
use moot_mgr::manager_config::ManagerConfig;

/// A fresh, unique scratch store path inside its OWN temp directory.
///
/// Each store gets a dedicated parent directory so that the prefs sidecar
/// (`<store-parent>/stats-prefs.json`) is unique per test. Putting the
/// store file directly in the shared temp dir would make every test share one
/// sidecar — leaking persisted overrides between tests and racing under
/// parallel execution. `start()` create_dir_all's this parent on open.
pub(super) fn scratch_store() -> String {
    std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()))
        .join("stats.sqlite")
        .to_string_lossy()
        .into_owned()
}

pub(super) fn started_manager() -> MootManager {
    let cfg = ManagerConfig::new(scratch_store(), 7 * 24 * 60 * 60, 3600);
    let mut m = MootManager::new(cfg);
    m.start().expect("store must open");
    m
}

/// As `started_manager`, with `daemon_base` given to the manager at construction. `Some`
/// routes its daemon proxies to that base and never reads the environment.
pub(super) fn started_manager_with_daemon_base(daemon_base: Option<String>) -> MootManager {
    let cfg = ManagerConfig::new(scratch_store(), 7 * 24 * 60 * 60, 3600);
    let mut m = MootManager::with_daemon_base(cfg, daemon_base);
    m.start().expect("store must open");
    m
}

pub(super) const NOW: f64 = 1_700_000_000.0;
