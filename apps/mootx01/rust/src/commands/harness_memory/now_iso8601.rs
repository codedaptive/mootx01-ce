use super::*;

/// Current UTC time as ISO 8601 string (e.g. `"2026-08-07T14:30:00Z"`).
pub(crate) fn now_iso8601() -> String {
    unix_secs_to_iso8601(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    )
}
