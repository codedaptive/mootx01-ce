//! `alpha_window_since`: the lower bound of the REM-ALPHA recall-trace window.

/// The ALPHA recall-trace window's lower bound: `now` floored to its
/// millisecond, the same floor `epoch_secs_to_iso8601` gives the upper bound,
/// less one dreaming tick (`tick_interval_ms`), in the millisecond form
/// `recall_trace.recalledAt` is stored in. The subtraction is in whole
/// milliseconds so the window is exactly one tick wide.
pub(super) fn alpha_window_since(now_epoch_secs: f64, tick_interval_ms: i64) -> String {
    let now_ms = (now_epoch_secs * 1000.0).floor() as i64;
    persistence_kit::timestamp::format_iso8601(now_ms.saturating_sub(tick_interval_ms))
}
