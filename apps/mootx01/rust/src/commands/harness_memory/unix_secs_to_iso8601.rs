use crate::core::civil_from_days::civil_from_days;

/// Convert Unix epoch seconds to an ISO 8601 UTC string.
///
/// Uses Howard Hinnant's civil-calendar algorithm (valid for all Gregorian
/// dates) via `core::civil_from_days`. No external dependency.
pub(crate) fn unix_secs_to_iso8601(secs: u64) -> String {
    let sec = secs % 60;
    let min = (secs / 60) % 60;
    let hour = (secs / 3600) % 24;
    let (y, m, d) = civil_from_days((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}T{hour:02}:{min:02}:{sec:02}Z")
}
