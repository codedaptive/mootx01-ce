//! `topology_epoch_seconds`: the governor's canonical UTC ISO-8601 text to epoch seconds.

/// Parse the governor's canonical UTC ISO-8601 timestamps into epoch seconds.
/// Fractional seconds are intentionally ignored: compact replay uses second
/// resolution. Non-canonical/non-UTC values degrade to `None`.
pub(crate) fn topology_epoch_seconds(value: Option<&str>) -> Option<i64> {
    let b = value?.as_bytes();
    if b.len() < 20 || *b.last()? != b'Z'
        || b[4] != b'-' || b[7] != b'-' || b[10] != b'T'
        || b[13] != b':' || b[16] != b':' {
        return None;
    }
    fn digits(b: &[u8], start: usize, count: usize) -> Option<i64> {
        let mut n = 0_i64;
        for &v in b.get(start..start + count)? {
            if !v.is_ascii_digit() { return None; }
            n = n * 10 + i64::from(v - b'0');
        }
        Some(n)
    }
    let mut year = digits(b, 0, 4)?;
    let month = digits(b, 5, 2)?;
    let day = digits(b, 8, 2)?;
    let hour = digits(b, 11, 2)?;
    let minute = digits(b, 14, 2)?;
    let second = digits(b, 17, 2)?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day)
        || hour >= 24 || minute >= 60 || second >= 61 {
        return None;
    }
    if month <= 2 { year -= 1; }
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let adjusted_month = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * adjusted_month + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}
