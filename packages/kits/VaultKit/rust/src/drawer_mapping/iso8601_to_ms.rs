/// Parse an ISO8601 string of the form `YYYY-MM-DDTHH:MM:SS[.mmm]Z` to
/// milliseconds-since-epoch. Returns `None` on parse failure.
pub(crate) fn iso8601_to_ms(s: &str) -> Option<i64> {
    // Minimal parser for the substrate's canonical timestamp text form.
    if s.len() < 20 {
        return None;
    }
    let year: i64 = s[0..4].parse().ok()?;
    let month: i64 = s[5..7].parse().ok()?;
    let day: i64 = s[8..10].parse().ok()?;
    let hour: i64 = s[11..13].parse().ok()?;
    let min: i64 = s[14..16].parse().ok()?;
    let sec: i64 = s[17..19].parse().ok()?;
    let millis: i64 = if s.len() > 20 && s.as_bytes()[19] == b'.' {
        let frac_end = s[20..].find(|c: char| !c.is_ascii_digit()).map_or(s.len(), |i| 20 + i);
        let frac_str = &s[20..frac_end];
        // Pad or truncate to 3 decimal digits (milliseconds).
        let padded = format!("{:0<3}", frac_str);
        padded[..3.min(padded.len())].parse().ok()?
    } else {
        0
    };
    let days = days_since_epoch(year, month, day);
    let total_secs = days * 86400 + hour * 3600 + min * 60 + sec;
    Some(total_secs * 1000 + millis)
}

/// Days since 1970-01-01 for the given (year, month, day) in UTC.
fn days_since_epoch(year: i64, month: i64, day: i64) -> i64 {
    // Reuse the same Howard Hinnant algorithm inverted.
    let y = if month <= 2 { year - 1 } else { year };
    let m = if month <= 2 { month + 9 } else { month - 3 };
    let era = y / 400;
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + (day - 1);
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
