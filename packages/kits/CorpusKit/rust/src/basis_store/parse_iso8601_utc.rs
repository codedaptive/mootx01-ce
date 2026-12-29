// parse_iso8601_utc.rs: `parse_iso8601_utc`, the kit-canonical ISO8601 UTC text to Unix seconds.

/// Parse a kit-canonical ISO8601 UTC timestamp ("YYYY-MM-DDTHH:MM:SS[.fff]Z")
/// into seconds-since-epoch. Inline (no external date crate, C-1). Only the
/// UTC 'Z' form the SQLite backend writes is supported; any fractional part
/// is ignored (the kit stores whole-second precision). Returns `None` on a
/// malformed string.
pub(crate) fn parse_iso8601_utc(s: &str) -> Option<i64> {
    // Expected shape: YYYY-MM-DDTHH:MM:SS optionally followed by .fff and 'Z'.
    let bytes = s.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let num = |a: usize, b: usize| -> Option<i64> { s.get(a..b)?.parse::<i64>().ok() };
    // Separators must be exactly where ISO8601 puts them.
    if bytes[4] != b'-' || bytes[7] != b'-' || bytes[10] != b'T'
        || bytes[13] != b':' || bytes[16] != b':'
    {
        return None;
    }
    let year = num(0, 4)?;
    let month = num(5, 7)?;
    let day = num(8, 10)?;
    let hour = num(11, 13)?;
    let minute = num(14, 16)?;
    let second = num(17, 19)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Days since the Unix epoch via the standard civil-from-days algorithm
    // (Howard Hinnant's date arithmetic), valid for the proleptic Gregorian
    // calendar across all years the kit will ever store.
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400; // [0, 399]
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    let days = era * 146_097 + doe - 719_468; // days since 1970-01-01
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}
