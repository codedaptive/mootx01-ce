//! `iso8601_seconds`: a Unix time as the UTC ISO 8601 instant Swift's
//! `ISO8601DateFormatter` writes by default.

const SECONDS_PER_DAY: i64 = 86_400;

/// `epoch_seconds` as `YYYY-MM-DDTHH:MM:SSZ`: UTC, whole seconds.
///
/// The date comes from Howard Hinnant's `civil_from_days` algorithm over the
/// proleptic Gregorian calendar, so no date crate is needed. The day count is
/// shifted to start on 0000-03-01, which puts the leap day last in each
/// 400-year era (146,097 days).
pub(crate) fn iso8601_seconds(epoch_seconds: i64) -> String {
    let days = epoch_seconds.div_euclid(SECONDS_PER_DAY);
    let second_of_day = epoch_seconds.rem_euclid(SECONDS_PER_DAY);
    // 719,468 days run from 0000-03-01 to 1970-01-01.
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 { month_from_march + 3 } else { month_from_march - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        second_of_day / 3_600,
        second_of_day % 3_600 / 60,
        second_of_day % 60
    )
}
