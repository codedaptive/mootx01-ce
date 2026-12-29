use super::*;

/// Format current UTC wall-clock time for outbox, identity and pairing stamps.
///
/// Skew holds instead pass the pull's sampled instant to `iso8601_utc_from_secs`.
pub(super) fn iso8601_utc_now() -> String {
    let total_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    iso8601_utc_from_secs(i64::try_from(total_secs).unwrap_or(i64::MAX))
}
