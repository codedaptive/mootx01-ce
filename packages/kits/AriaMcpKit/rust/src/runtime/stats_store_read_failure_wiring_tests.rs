// codechi:test rit
//! The serve path reads the monitoring flag once after the stats store opens.
//! Swift (`AriaResident+InstallManagerTelemetry.swift`) skips the whole telemetry wiring and logs when
//! that read fails; `monitoring_flag_for_wiring` returns the error so Rust does
//! the same instead of wiring telemetry with monitoring off.
use crate::test_scratch::ScratchDir;

fn opened_store(scratch: &ScratchDir) -> (String, observer_sink::StatsStore) {
    let path = scratch.join("stats.sqlite").to_string_lossy().into_owned();
    let store = observer_sink::StatsStore::new(&path).expect("stats store builds on a file path");
    store.open().expect("stats store opens");
    (path, store)
}

// K-773: no twin by name. Swift's counterpart is
// `telemetryWiringInstallsNothingWhenTheFlagCannotBeRead`, which drives
// `AriaResident.wireManagerTelemetry` end to end; Rust tests the flag read
// `run_mounted_with` gates its wiring on (`monitoring_flag_for_wiring`).
#[test]
fn stats_store_read_failure_flag_for_wiring_is_err_with_the_error_text() {
    let scratch = ScratchDir::new("wiring-flag-failure");
    let (path, store) = opened_store(&scratch);
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization refused for the stats store file")
        .expect("open the stats store file");
    conn.execute_batch("DROP TABLE control").expect("drop the control table");

    let error = super::monitoring_flag_for_wiring(&store)
        .expect_err("an unreadable flag is an error, never a default");
    assert!(
        error.contains("no such table") && error.contains("control"),
        "the error carries the read's error text, got {error:?}"
    );
}

// K-773: no Swift twin. Swift tests only the unreadable-flag wiring path.
#[test]
fn stats_store_read_failure_flag_for_wiring_reads_the_seeded_flag() {
    let scratch = ScratchDir::new("wiring-flag-success");
    let (_path, store) = opened_store(&scratch);
    // A fresh store seeds monitoring "1".
    assert_eq!(super::monitoring_flag_for_wiring(&store), Ok(true));
    store.set_monitoring_enabled(false).expect("turn monitoring off");
    assert_eq!(super::monitoring_flag_for_wiring(&store), Ok(false));
}
