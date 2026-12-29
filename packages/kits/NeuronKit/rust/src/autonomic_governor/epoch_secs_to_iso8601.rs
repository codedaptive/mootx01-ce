// autonomic_governor/epoch_secs_to_iso8601.rs
//
// The `epoch_secs_to_iso8601` function.

use super::days_to_ymd::days_to_ymd;

// ── ISO8601 helpers ───────────────────────────────────────────────────────────

/// Format epoch seconds as an ISO8601 UTC string (`YYYY-MM-DDTHH:MM:SSZ`):
/// the topology snapshot's `generated_ts`. Recall-trace window bounds use
/// `recall_window_bound` (milliseconds) instead.
pub(super) fn epoch_secs_to_iso8601(epoch_secs: i64) -> String {
    // Hand-rolled to avoid a chrono dependency. Correct for the range of
    // epoch values the governor will ever see (year 2001–2100, UTC).
    let secs = epoch_secs.max(0) as u64;
    let s = secs % 60;
    let m = (secs / 60) % 60;
    let h = (secs / 3600) % 24;
    let days = secs / 86400;
    // Gregorian calendar from days since 1970-01-01.
    let (year, month, day) = days_to_ymd(days);
    format!("{year:04}-{month:02}-{day:02}T{h:02}:{m:02}:{s:02}Z")
}
