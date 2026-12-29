//! curl's give-up bounds.

/// curl's give-up bounds, for the release path and the models fetch alike:
/// 30 s to connect, and a transfer that moves less than 1 byte a second for
/// 60 s (one that has gone silent) is stopped. The Swift side uses the same bound:
/// `CappedDownload.fetchIdleTimeoutSeconds`, URLSession's 60 s idle bound;
/// connecting falls inside that bound there.
pub(crate) const CURL_TIMEOUTS: [&str; 6] = ["--connect-timeout", "30", "--speed-limit", "1", "--speed-time", "60"];
