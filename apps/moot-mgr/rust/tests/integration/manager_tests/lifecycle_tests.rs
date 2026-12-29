use moot_mgr::manager::MootManager;
use moot_mgr::manager_config::ManagerConfig;

use super::support::{scratch_store, started_manager};

// ───────────────────────────── lifecycle / store ───────────────────────────

#[test]
fn monitoring_switch_round_trips() {
    let mut m = started_manager();
    // ObserverSink's tests pin the fresh-store ON seed.
    m.set_monitoring(false).unwrap();
    assert!(!m.is_monitoring().unwrap());
    m.set_monitoring(true).unwrap();
    assert!(m.is_monitoring().unwrap());
    m.stop();
}

#[test]
fn start_is_idempotent() {
    let cfg = ManagerConfig::new(scratch_store(), 100, 100);
    let mut m = MootManager::new(cfg);
    m.start().unwrap();
    // Re-open cleanly (StatsStore::open is forward-only).
    m.start().unwrap();
    m.stop();
}

mod contract_coverage {
    use super::*;

    /// Monitoring remains off when a new manager opens the same store (MOOT_MGR_SPEC:209).
    #[test]
    fn monitoring_off_persists_across_restart() {
        let path = scratch_store();
        let mut first = MootManager::new(ManagerConfig::new(path.clone(), 100, 100));
        first.start().unwrap();
        first.set_monitoring(false).unwrap();
        first.stop();
        let mut second = MootManager::new(ManagerConfig::new(path, 100, 100));
        second.start().unwrap();
        assert!(!second.is_monitoring().unwrap());
        second.stop();
    }
}

#[test]
fn start_refuses_v6_store_with_upgrade_line() {
    use moot_mgr::manager::ManagerError;
    use persistence_kit::sqlite::SqliteStorage;
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
    use persistence_kit::{SchemaDeclaration, Storage};

    let path = scratch_store();
    std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
    let storage = SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    )).unwrap();
    storage.open(&SchemaDeclaration::new("ObserverSink", 6, vec![])).unwrap();
    storage.close().unwrap();

    let mut manager = MootManager::new(ManagerConfig::new(path, 100, 100));
    let error = manager.start().unwrap_err();
    assert_eq!(error.to_string(), "ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade");
    assert_eq!(
        moot_mgr::fatal_line::fatal_line("cannot open store", &error.to_string(), &[]),
        "moot-mgr: cannot open store: ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade"
    );
    assert!(matches!(manager.is_monitoring(), Err(ManagerError::NotStarted)));
}
