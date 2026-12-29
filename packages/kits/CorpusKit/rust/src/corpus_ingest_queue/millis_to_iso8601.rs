// millis_to_iso8601.rs: `millis_to_iso8601`, rendering the capture instant, with its
// civil-date helper `civil_from_days`.
//
// The ISO8601 helpers below produce UTC timestamps with millisecond precision, the form the
// capture instant uses. They are implemented by hand (no chrono dependency; kits carry zero
// external deps beyond the approved set) with Howard Hinnant's civil-date algorithms.
// GeniusLocusKit's intake.rs carries equivalents; CorpusKit cannot depend on GLK (layering),
// so the small, deterministic helpers are duplicated here rather than shared.

/// Render milliseconds-since-epoch as `YYYY-MM-DDThh:mm:ss.sssZ`.
pub(super) fn millis_to_iso8601(millis: i64) -> String {
    let secs = millis.div_euclid(1000);
    let frac_millis = millis.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let hh = secs_of_day / 3600;
    let mm = (secs_of_day % 3600) / 60;
    let ss = secs_of_day % 60;
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z",
        y, m, d, hh, mm, ss, frac_millis
    )
}

/// Civil (y, m, d) from days-since-1970 — Howard Hinnant (inverse).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
