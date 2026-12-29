// codechi:test zut
//! Tests: ISO 8601 time formatting.

use super::super::*;

// ── ISO 8601 time ─────────────────────────────────────────────────────────

#[test]
fn iso8601_unix_epoch() {
    // 0 seconds = 1970-01-01T00:00:00Z
    assert_eq!(unix_secs_to_iso8601(0), "1970-01-01T00:00:00Z");
}

#[test]
fn iso8601_known_date() {
    // 2026-08-07 is 20672 days after 1970-01-01: 20454 days to 2026-01-01,
    // plus 218 days into 2026 (Jan 1 to Aug 7).
    // 20672 * 86400 = 1786060800
    assert_eq!(unix_secs_to_iso8601(1786060800), "2026-08-07T00:00:00Z");
}

#[test]
fn iso8601_time_components() {
    // 1786060800 + 14*3600 + 30*60 + 45 = 1786060800 + 52245 = 1786113045
    assert_eq!(unix_secs_to_iso8601(1786113045), "2026-08-07T14:30:45Z");
}

#[test]
fn iso8601_leap_day() {
    // 2000-02-29 is a valid date (leap year).
    // Days from 1970 to 2000-02-29:
    //   1970-2000: 30*365 + 7 leap years (72,76,80,84,88,92,96) = 10950+7=10957
    //   Jan=31, Feb1-29=29 → 31+28=59 days into 2000 for Feb 29 = day 60 (1-indexed)
    //   = 10957 + 59 = 11016 days
    //   11016 * 86400 = 951782400
    assert_eq!(unix_secs_to_iso8601(951782400), "2000-02-29T00:00:00Z");
}
