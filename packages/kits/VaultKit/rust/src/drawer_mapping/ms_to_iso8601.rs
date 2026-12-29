/// Convert milliseconds-since-epoch to a LocusKit-compatible ISO8601 string
/// with fractional seconds.
/// Format: `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub(crate) fn ms_to_iso8601(ms: i64) -> String {
    let secs = ms / 1000;
    let millis = ms.unsigned_abs() % 1000;
    let (year, month, day, hour, min, sec) = secs_to_ymdhms(secs);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}.{millis:03}Z")
}

/// Decompose Unix seconds to (year, month, day, hour, minute, second) UTC.
/// Gregorian calendar computation using Howard Hinnant's algorithm —
/// no external dependencies.
fn secs_to_ymdhms(secs: i64) -> (i64, u8, u8, u8, u8, u8) {
    let sec = (secs.rem_euclid(60)) as u8;
    let min = ((secs / 60).rem_euclid(60)) as u8;
    let hour = ((secs / 3600).rem_euclid(24)) as u8;
    let days = secs.div_euclid(86400);

    // https://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u8, d as u8, hour, min, sec)
}
