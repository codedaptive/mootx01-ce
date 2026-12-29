// topology_analysis/epoch_to_iso8601.rs
//
// The `epoch_to_iso8601` function.

// MARK: epoch → ISO-8601

/// Format epoch MILLISECONDS as "YYYY-MM-DDTHH:MM:SSZ" (UTC, second
/// precision — topology timestamps are display values). Hand-rolled
/// civil-from-days (Howard Hinnant's algorithm) — no chrono, per the
/// no-external-deps constraint. 400-year leap cycles are exact; negative
/// (pre-1970) values split via Euclidean division so the time-of-day components
/// are always in range.
pub fn epoch_to_iso8601(epoch_ms: i64) -> String {
    // The civil-from-days math is seconds-based; reduce ms → seconds here.
    let secs = epoch_ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (hh, mm, ss) = (rem / 3600, (rem % 3600) / 60, rem % 60);

    // Civil-from-days: shift epoch to 0000-03-01-based eras of 146,097 days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}
