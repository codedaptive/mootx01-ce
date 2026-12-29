/// Format supplied epoch seconds as ISO8601 UTC without reading the clock.
/// Implemented without chrono to avoid a new dependency; precision is seconds.
pub(super) fn iso8601_utc_from_secs(secs: i64) -> String {
    // Clamp negative seconds to the epoch: epoch_days_to_date takes unsigned days
    // and cannot represent dates before 1970-01-01.
    let total_secs = u64::try_from(secs).unwrap_or(0);
    let sec = total_secs % 60;
    let total_mins = total_secs / 60;
    let min = total_mins % 60;
    let total_hours = total_mins / 60;
    let hour = total_hours % 24;
    let days = total_hours / 24;  // days since 1970-01-01
    let (year, month, day) = epoch_days_to_date(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, min, sec
    )
}

/// Convert days-since-epoch (1970-01-01) to a (year, month, day) calendar date.
/// Implements the proleptic Gregorian calendar; correct for years 1970–2099
/// (the only range relevant to received_at timestamps).
fn epoch_days_to_date(mut days: u64) -> (u32, u8, u8) {
    let mut year: u32 = 1970;
    loop {
        let days_in_year: u64 = if is_leap_year(year) { 366 } else { 365 };
        if days < days_in_year {
            break;
        }
        days -= days_in_year;
        year += 1;
    }
    let leap = is_leap_year(year);
    let month_lengths: [u8; 12] = [
        31, if leap { 29 } else { 28 },
        31, 30, 31, 30, 31, 31, 30, 31, 30, 31,
    ];
    let mut month: u8 = 1;
    for &mlen in &month_lengths {
        if days < mlen as u64 {
            break;
        }
        days -= mlen as u64;
        month += 1;
    }
    (year, month, days as u8 + 1)
}

/// Returns true if `year` is a leap year in the Gregorian calendar.
fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}
