//! `iso8601_utc`: epoch seconds as ISO8601 UTC at second precision.

/// Epoch seconds → ISO8601 UTC with seconds precision
/// (`2026-08-02T12:00:00Z`). Howard Hinnant's civil_from_days algorithm;
/// no external time crate (C-1). The calendar is proleptic Gregorian. Swift's
/// ISO8601DateFormatter `.withInternetDateTime` output is not byte-identical to
/// it at the ancient end: BUG K-159, for -62135596800000 ms Swift's Foundation
/// formatter prints `0001-01-03T00:00:00Z` while this prints
/// `0001-01-01T00:00:00Z` (calendar difference; the cause is not yet ruled).
pub fn iso8601_utc(epoch_secs: i64) -> String {
    let days = epoch_secs.div_euclid(86_400);
    let secs_of_day = epoch_secs.rem_euclid(86_400);
    let (h, m, s) = (secs_of_day / 3600, (secs_of_day % 3600) / 60, secs_of_day % 60);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mth = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mth <= 2 { y + 1 } else { y };
    format!("{y:04}-{mth:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}
