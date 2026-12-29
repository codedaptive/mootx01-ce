// query_date_window/shift_iso_day.rs
//
// The `shift_iso_day` function.

/// Shifts the DATE part of a fixed-shape ISO string by `days`, preserving
/// the time-of-day suffix. Hinnant days-from-civil / civil-from-days pure
/// integer math — no clock.
pub fn shift_iso_day(iso: &str, days: i64) -> String {
    let y: i64 = iso[0..4].parse().unwrap_or(1970);
    let m: i64 = iso[5..7].parse().unwrap_or(1);
    let d: i64 = iso[8..10].parse().unwrap_or(1);
    let suffix = &iso[10..];
    // days_from_civil (Hinnant)
    let yy = if m <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let z = era * 146_097 + doe - 719_468 + days;
    // civil_from_days (Hinnant)
    let z2 = z + 719_468;
    let era2 = if z2 >= 0 { z2 } else { z2 - 146_096 } / 146_097;
    let doe2 = z2 - era2 * 146_097;
    let yoe2 = (doe2 - doe2 / 1460 + doe2 / 36_524 - doe2 / 146_096) / 365;
    let yr = yoe2 + era2 * 400;
    let doy2 = doe2 - (365 * yoe2 + yoe2 / 4 - yoe2 / 100);
    let mp2 = (5 * doy2 + 2) / 153;
    let day = doy2 - (153 * mp2 + 2) / 5 + 1;
    let mon = if mp2 < 10 { mp2 + 3 } else { mp2 - 9 };
    let year = if mon <= 2 { yr + 1 } else { yr };
    format!("{year:04}-{mon:02}-{day:02}{suffix}")
}
