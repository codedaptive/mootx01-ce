use crate::core::civil_from_days::civil_from_days;

/// Convert `SystemTime` to ISO 8601 UTC string (e.g. `2026-08-12T14:05:00Z`).
/// Hand-rolled — no chrono dependency.
pub(super) fn system_time_to_iso8601(t: std::time::SystemTime) -> String {
    use std::time::{Duration, UNIX_EPOCH};
    let secs = t.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO).as_secs() as i64;
    let (y, mo, d, h, min, s) = secs_to_ymd_hms(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{min:02}:{s:02}Z")
}

/// Decompose a Unix timestamp (seconds since epoch) into (year, month, day,
/// hour, minute, second) UTC components.
///
/// Uses Howard Hinnant's civil-from-days algorithm for the date part, plus
/// standard modular arithmetic for time-of-day.
fn secs_to_ymd_hms(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let time_of_day = secs.rem_euclid(86400) as u32;
    let h = time_of_day / 3600;
    let min = (time_of_day % 3600) / 60;
    let s = time_of_day % 60;

    // Days since the Unix epoch (1970-01-01).
    let days = secs.div_euclid(86400);
    let (y, mo, d) = civil_from_days(days);
    (y, mo, d, h, min, s)
}
