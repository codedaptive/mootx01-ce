//! The fixed UTC ISO8601 second shape back to epoch milliseconds.

/// Inverse of `epoch_ms_to_iso` for the fixed "YYYY-MM-DDTHH:MM:SSZ" bound
/// shape (days-from-civil, Hinnant). Feeds the EventAfter/EventBefore filter
/// bounds of the dated grab. Malformed input returns None — the caller
/// treats that window filter as absent rather than fabricating an epoch.
pub fn iso_to_epoch_ms(iso: &str) -> Option<i64> {
    if iso.len() != 20 || !iso.ends_with('Z') {
        return None;
    }
    let y: i64 = iso[0..4].parse().ok()?;
    let m: i64 = iso[5..7].parse().ok()?;
    let d: i64 = iso[8..10].parse().ok()?;
    let hh: i64 = iso[11..13].parse().ok()?;
    let mm: i64 = iso[14..16].parse().ok()?;
    let ss: i64 = iso[17..19].parse().ok()?;
    let yy = if m <= 2 { y - 1 } else { y };
    let era = if yy >= 0 { yy } else { yy - 399 } / 400;
    let yoe = yy - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 86_400) + hh * 3600 + mm * 60 + ss) * 1000)
}
