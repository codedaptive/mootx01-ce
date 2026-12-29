// codechi:test zit
//! Tests of `host_utc_offset_seconds_at` against the host's own timezone data.
use super::host_utc_offset_seconds_at::host_utc_offset_seconds_at;
#[cfg(unix)]
use super::next_local_midnight_ms::next_local_midnight_ms;

#[test]
fn host_offset_is_a_plausible_utc_offset() {
    // The host primitive is the one part that cannot be asserted against
    // a fixed expectation — it reports whatever zone the machine is in.
    // ±14h is the widest real IANA offset, so anything outside it means
    // the struct layout or the CRT call is wrong, not that the box is in
    // an unusual timezone.
    let now_secs = {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    };
    let offset = host_utc_offset_seconds_at(now_secs);
    assert!(
        (-50_400..=50_400).contains(&offset),
        "host_utc_offset_seconds_at returned {offset}, outside the ±14h range"
    );
}

/// TZ and libc's cached zone are read by C getenv/localtime callers outside
/// this module; every concurrently spawned child also inherits TZ. A private
/// writer lock cannot isolate those readers, so the cases run in one child.
#[cfg(unix)]
#[test]
fn real_host_zones_resolve_the_same_boundaries_as_swift() {
    if crate::build_serial::test_process::run_in_child() { return; }

    extern "C" {
        /// Re-reads `TZ` into libc's cached zone state. `setenv` alone does
        /// not do this — without it `localtime_r` keeps answering for the
        /// previous zone.
        fn tzset();
    }

    // (zone, grant instant ms, expected expiry ms). Expected values are
    // Foundation's, measured for the same inputs.
    let cases: [(&str, i64, i64); 8] = [
        // Spring forward.
        ("America/New_York", 1_772_947_800_000, 1_773_028_800_000),
        // Fall-back day, and a grant inside it.
        ("America/New_York", 1_793_462_400_000, 1_793_505_600_000),
        ("America/New_York", 1_793_507_400_000, 1_793_595_600_000),
        // Skipped local midnight (spring forward AT 00:00).
        ("America/Havana", 1_772_902_800_000, 1_772_946_000_000),
        // Ambiguous local midnight (rewind 01:00 → 00:00): earlier wins.
        ("America/Havana", 1_793_462_400_000, 1_793_505_600_000),
        // No-DST zone at a half-hour offset, and UTC.
        ("Asia/Kolkata", 1_772_910_000_000, 1_772_994_600_000),
        ("UTC", 1_751_641_200_000, 1_751_673_600_000),
        // A zone whose DST shift is 30 minutes, not an hour.
        ("Australia/Lord_Howe", 1_775_352_600_000, 1_775_395_800_000),
    ];

    let original = std::env::var("TZ").ok();
    let mut failures: Vec<String> = Vec::new();
    for (zone, granted_at, expected) in cases {
        std::env::set_var("TZ", zone);
        unsafe { tzset() };
        let actual = next_local_midnight_ms(granted_at, host_utc_offset_seconds_at);
        if actual != expected {
            failures.push(format!(
                "{zone}: grant {granted_at} -> expiry {actual}, expected {expected}"
            ));
        }
    }
    // Restore before asserting, so a failure cannot leave the process in a
    // foreign timezone for whatever runs next.
    match original {
        Some(tz) => std::env::set_var("TZ", tz),
        None => std::env::remove_var("TZ"),
    }
    unsafe { tzset() };

    assert!(
        failures.is_empty(),
        "host-timezone resolution disagrees with the Swift port:\n{}",
        failures.join("\n")
    );
}
