// iso8601_to_millis.rs: `iso8601_to_millis`, parsing the capture instant, with its civil-date
// helper `days_from_civil`.
//
// The ISO8601 helpers below produce UTC timestamps with millisecond precision, the form the
// capture instant uses. They are implemented by hand (no chrono dependency; kits carry zero
// external deps beyond the approved set) with Howard Hinnant's civil-date algorithms.
// GeniusLocusKit's intake.rs carries equivalents; CorpusKit cannot depend on GLK (layering),
// so the small, deterministic helpers are duplicated here rather than shared.

/// Parse `YYYY-MM-DDThh:mm:ss.sssZ` back to milliseconds since epoch, or `None`
/// if the string does not match that exact shape.
pub(super) fn iso8601_to_millis(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() != 24
        || b[4] != b'-'
        || b[7] != b'-'
        || b[10] != b'T'
        || b[13] != b':'
        || b[16] != b':'
        || b[19] != b'.'
        || b[23] != b'Z'
    {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    let hh: i64 = s.get(11..13)?.parse().ok()?;
    let mm: i64 = s.get(14..16)?.parse().ok()?;
    let ss: i64 = s.get(17..19)?.parse().ok()?;
    let frac: i64 = s.get(20..23)?.parse().ok()?;
    let days = days_from_civil(y, m, d);
    let secs = days * 86_400 + hh * 3600 + mm * 60 + ss;
    Some(secs * 1000 + frac)
}

/// Days from 1970-01-01 for a civil (y, m, d) date — Howard Hinnant.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}
