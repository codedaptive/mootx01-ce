use crate::drawer_mapping::iso8601_to_ms;

/// Schema v1 event_time parser: UTC ISO8601 with a REQUIRED trailing "Z".
/// Exactly two shapes are accepted — `YYYY-MM-DDTHH:MM:SSZ` and
/// `YYYY-MM-DDTHH:MM:SS.fffZ` (milliseconds, exactly 3 fraction digits).
/// Component ranges and the calendar (month lengths, leap years) are
/// validated EXPLICITLY — `iso8601_to_ms` alone would silently accept
/// out-of-range components and ignore offset suffixes.
pub(super) fn parse_utc_iso8601_ms(s: &str) -> Option<i64> {
    let bytes = s.as_bytes();
    if !s.ends_with('Z') {
        return None;
    }
    match bytes.len() {
        20 => {}
        24 => {
            if bytes[19] != b'.' {
                return None;
            }
            if !bytes[20..23].iter().all(u8::is_ascii_digit) {
                return None;
            }
        }
        _ => return None,
    }
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }
    const DIGIT_INDEXES: [usize; 14] = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18];
    if !DIGIT_INDEXES.iter().all(|&i| bytes[i].is_ascii_digit()) {
        return None;
    }
    let field = |range: std::ops::Range<usize>| -> i64 { s[range].parse().unwrap() };
    let year = field(0..4);
    let month = field(5..7);
    let day = field(8..10);
    let hour = field(11..13);
    let minute = field(14..16);
    let second = field(17..19);
    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=days_in_month[(month - 1) as usize]).contains(&day) {
        return None;
    }
    // Shape and calendar are valid; `iso8601_to_ms` computes the instant
    // (it reads the same fixed positions and the optional 3-digit fraction).
    iso8601_to_ms(s)
}
