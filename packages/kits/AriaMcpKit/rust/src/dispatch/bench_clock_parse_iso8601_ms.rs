//! `bench_clock_parse_iso8601_ms`: the bench clock's ISO8601 parser, with its
//! private day-count helper.

#[cfg(test)]
mod bench_clock_tests;

/// Parse an ISO8601 UTC instant to epoch milliseconds.
///
/// Accepts `YYYY-MM-DDTHH:MM:SSZ`, `YYYY-MM-DDTHH:MM:SS+00:00`, and
/// `YYYY-MM-DDTHH:MM:SS.mmmZ` (fractional seconds, 3-digit truncation).
/// Used exclusively by `bench_clock_now()` — not a general-purpose parser.
/// Lives in the `dispatch` module so `bench_clock_now` has no cross-module dependency.
pub(crate) fn bench_clock_parse_iso8601_ms(s: &str) -> Option<i64> {
    let s = s
        .trim_end_matches('Z')
        .trim_end_matches("+00:00")
        .trim_end_matches("+0000");
    let (s, millis) = if let Some(dot_pos) = s.rfind('.') {
        let frac: String = s[dot_pos + 1..].chars().take(3).collect();
        let mut ms: i64 = frac.parse().ok()?;
        for _ in frac.len()..3 { ms *= 10; }
        (&s[..dot_pos], ms)
    } else {
        (s, 0i64)
    };
    let parts: Vec<&str> = s.split('T').collect();
    if parts.len() != 2 { return None; }
    let date_parts: Vec<i64> = parts[0].split('-').filter_map(|p| p.parse().ok()).collect();
    let time_parts: Vec<i64> = parts[1].split(':').filter_map(|p| p.parse().ok()).collect();
    if date_parts.len() < 3 || time_parts.len() < 3 { return None; }
    let (y, m, d) = (date_parts[0], date_parts[1], date_parts[2]);
    let (h, min, sec) = (time_parts[0], time_parts[1], time_parts[2]);
    // Days-from-epoch via Howard Hinnant's algorithm.
    let days = bench_clock_days_from_ymd(y, m, d)?;
    let secs = days.checked_mul(86400)?
        .checked_add(h.checked_mul(3600)?)?
        .checked_add(min.checked_mul(60)?)?
        .checked_add(sec)?;
    secs.checked_mul(1000)?.checked_add(millis)
}

fn bench_clock_days_from_ymd(y: i64, m: i64, d: i64) -> Option<i64> {
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None; }
    let y = if m <= 2 { y - 1 } else { y };
    let m = if m <= 2 { m + 9 } else { m - 3 };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}
