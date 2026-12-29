//! [`ms_to_iso8601_utc`]: the control routes' expiry formatter.

/// Convert epoch-milliseconds to an ISO8601 UTC string
/// (`YYYY-MM-DDTHH:MM:SSZ`). Pure Rust stdlib — no chrono dependency.
///
/// Uses the "civil from days" algorithm by Howard Hinnant:
/// <https://howardhinnant.github.io/date_algorithms.html>
pub(super) fn ms_to_iso8601_utc(ms: i64) -> String {
    let secs = ms.saturating_div(1000);
    let time_of_day_s = secs.rem_euclid(86_400);
    let day_number = (secs - time_of_day_s) / 86_400;

    let hour = time_of_day_s / 3600;
    let min = (time_of_day_s % 3600) / 60;
    let sec = time_of_day_s % 60;

    // civil_from_days: maps days-since-epoch to (year, month, day)
    let z = day_number + 719_468;
    let era: i64 = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}Z")
}
