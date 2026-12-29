// codechi:test zit
// manager_tests.rs (unit group) — manager tests that open no store and touch no files:
// the not-started error and the CLI parser. The tests on a started manager's store, the
// daemon proxies and ManagerConfig resolution from a scratch config directory are in
// tests/integration/manager_tests.rs.

use moot_mgr::manager::{ManagerError, MootManager};
use moot_mgr::manager_cli::{self, ManagerCommand};
use moot_mgr::manager_config::ManagerConfig;

/// A fresh, unique scratch store path inside its OWN temp directory. Only the path is
/// built; nothing is created on disk until a manager starts.
fn scratch_store() -> String {
    std::env::temp_dir()
        .join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()))
        .join("stats.sqlite")
        .to_string_lossy()
        .into_owned()
}

// ───────────────────────────── lifecycle / store ───────────────────────────

#[test]
fn manager_error_from_observer_sink_error() {
    use observer_sink::ObserverSinkError;
    use persistence_kit::StorageError;

    let upgrade = "ObserverSink stats store schema version 6 is below 7; run mootx01 upgrade";
    let storage = StorageError::SchemaMismatch { expected: 7, actual: 6 };
    for (error, expected, message) in [
        (
            ObserverSinkError::MigrationRequired { stored: 6, required: 7 },
            ManagerError::ObserverSink { reason: upgrade.into() },
            upgrade,
        ),
        (
            ObserverSinkError::Storage(storage.clone()),
            ManagerError::from(storage),
            "storage error: SchemaMismatch { expected: 7, actual: 6 }",
        ),
    ] {
        let actual = ManagerError::from(error);
        assert_eq!(actual, expected);
        assert_eq!(actual.to_string(), message);
    }
}

#[test]
fn operations_before_start_error() {
    let cfg = ManagerConfig::new(scratch_store(), 100, 100);
    let m = MootManager::new(cfg);
    assert!(matches!(m.is_monitoring(), Err(ManagerError::NotStarted)));
}

// ───────────────────────────── CLI parse ───────────────────────────────────

#[test]
fn cli_parse_recognises_commands() {
    let s = |a: &[&str]| manager_cli::parse(&a.iter().map(|x| x.to_string()).collect::<Vec<_>>());
    assert_eq!(s(&[]), Some(ManagerCommand::Help));
    assert_eq!(s(&["help"]), Some(ManagerCommand::Help));
    assert_eq!(s(&["status"]), Some(ManagerCommand::Status));
    assert_eq!(s(&["serve"]), Some(ManagerCommand::Serve));
    assert_eq!(s(&["monitoring", "on"]), Some(ManagerCommand::MonitoringOn));
    assert_eq!(s(&["monitoring", "off"]), Some(ManagerCommand::MonitoringOff));
    assert_eq!(s(&["monitoring", "status"]), Some(ManagerCommand::MonitoringStatus));
    assert_eq!(s(&["retention", "run"]), Some(ManagerCommand::RetentionRun));
    // Unknown forms → None.
    assert_eq!(s(&["monitoring"]), None);
    assert_eq!(s(&["retention"]), None);
    assert_eq!(s(&["bogus"]), None);
}
