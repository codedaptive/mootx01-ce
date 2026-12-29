// codechi:test zit
//! Tests of `derive` and its calendar formatting.

use super::*;

/// The `seconds_to_yyyymmddhhmmss` calendar function produces the
/// expected string for a known Unix timestamp.
///
/// 2025-06-19 00:00:00 UTC = 1_750_291_200 seconds since epoch.
/// 2026-06-19 00:00:00 UTC = 1_781_827_200 seconds since epoch.
#[test]
fn known_timestamp_formats_correctly() {
    assert_eq!(seconds_to_yyyymmddhhmmss(1_750_291_200), "20250619000000");
    assert_eq!(seconds_to_yyyymmddhhmmss(1_781_827_200), "20260619000000");
}

/// The `seconds_to_yyyymmddhhmmss` function handles the epoch itself.
#[test]
fn epoch_zero_formats_correctly() {
    assert_eq!(seconds_to_yyyymmddhhmmss(0), "19700101000000");
}

/// `derive()` returns a non-empty string under normal conditions.
///
/// We cannot assert the exact value (it depends on the test binary's
/// mtime), but we can confirm the function returns something non-empty
/// and either the env-override path or the derived path fires.
#[test]
fn derive_returns_non_empty() {
    // The env var is not removed before calling derive(). If MOOTX01_BUILD_SERIAL
    // is already set in the test environment, the override path fires — also fine;
    // either path returns a non-empty serial.
    let serial = derive();
    assert!(!serial.is_empty(), "derive() must return a non-empty serial");
}

/// The override is isolated from derive's concurrent readers and every
/// concurrently spawned child, which inherits the spawning process's env.
#[test]
fn env_override_is_honored() {
    if crate::build_serial::test_process::run_in_child() { return; }
    std::env::set_var("MOOTX01_BUILD_SERIAL", "TEST-OVERRIDE-XYZ");
    let serial = derive();
    std::env::remove_var("MOOTX01_BUILD_SERIAL");
    assert_eq!(serial, "TEST-OVERRIDE-XYZ");
}
