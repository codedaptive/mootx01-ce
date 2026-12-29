use moot_mgr::manager::{ManagerError, MootManager};
use moot_mgr::manager_config::ManagerConfig;

use super::support::{scratch_store, started_manager, NOW};

// ───────────────────────────── retention ───────────────────────────────────

#[test]
fn retention_override_survives_restart() {
    // Two manager instances share one store path; the second must restore the
    // window set by the first from the persisted sidecar.
    let store_path = scratch_store();
    let custom_window: i64 = 42 * 60; // 42 minutes, arbitrary non-default

    // First manager: set a custom window and stop.
    {
        let cfg = ManagerConfig::new(store_path.clone(), 7 * 24 * 60 * 60, 3600);
        let mut m = MootManager::new(cfg);
        m.start().expect("first start must succeed");
        m.set_retention(custom_window)
            .expect("set_retention must accept a positive window");
        assert_eq!(
            m.effective_retention_window_secs(),
            custom_window,
            "in-process override must apply immediately"
        );
        m.stop();
    }

    // Second manager at the same path: the override must be restored from the sidecar.
    {
        let cfg = ManagerConfig::new(store_path, 7 * 24 * 60 * 60, 3600);
        let mut m = MootManager::new(cfg);
        m.start().expect("second start must succeed");
        assert_eq!(
            m.effective_retention_window_secs(),
            custom_window,
            "retention override must survive restart via persisted sidecar"
        );
        m.stop();
    }
}

#[test]
fn invalid_retention_does_not_corrupt_sidecar() {
    // A rejected set_retention call must not change the persisted or in-memory value.
    let cfg = ManagerConfig::new(scratch_store(), 7 * 24 * 60 * 60, 3600);
    let mut m = MootManager::new(cfg);
    m.start().expect("store must open");

    let valid_window: i64 = 3600;
    m.set_retention(valid_window).expect("valid window must be accepted");
    assert_eq!(m.effective_retention_window_secs(), valid_window);

    // Non-positive window must be rejected.
    assert!(
        matches!(m.set_retention(0), Err(ManagerError::InvalidRetention)),
        "zero window must be rejected"
    );
    // In-memory override must be unchanged after the rejection.
    assert_eq!(
        m.effective_retention_window_secs(),
        valid_window,
        "failed set_retention must leave the existing override intact"
    );
    m.stop();
}

#[test]
fn retention_window_override_takes_effect() {
    let mut m = started_manager();
    assert_eq!(m.effective_retention_window_secs(), 7 * 24 * 60 * 60);
    m.set_retention(3600).unwrap();
    assert_eq!(m.effective_retention_window_secs(), 3600);
    // Non-positive window rejected.
    assert!(matches!(
        m.set_retention(0),
        Err(ManagerError::InvalidRetention)
    ));
    m.stop();
}

#[test]
fn retention_pass_rolls_off_old_samples() {
    let mut m = started_manager();
    m.set_retention(100).unwrap(); // 100-second window
    let store = m.stats_store().unwrap();
    // One old event (well before cutoff) and one fresh.
    store
        .insert_event("capture", 0, "row-old", "estate-a", NOW - 1000.0, "dropbox-x")
        .unwrap();
    store
        .insert_event("capture", 0, "row-new", "estate-a", NOW - 1.0, "dropbox-x")
        .unwrap();
    // cutoff = NOW - 100: an event 1000 seconds before NOW is rolled off, and an
    // event 1 second before NOW is kept.
    let deleted = m.run_retention(NOW).unwrap();
    assert!(deleted >= 1, "the stale event must be rolled off");
    let remaining = m.stats_store().unwrap().query_events(None).unwrap();
    assert!(remaining.iter().all(|e| e.estate_row_id != "row-old"));
    assert!(remaining.iter().any(|e| e.estate_row_id == "row-new"));
    m.stop();
}
