use super::*;

/// Current UTC time as ISO 8601 string (fallback when mtime is unavailable).
pub(super) fn utc_now_iso8601() -> String {
    system_time_to_iso8601(std::time::SystemTime::now())
}
