//! `wall_now`: the wall clock in epoch milliseconds.

/// Wall-clock MILLISECONDS at the time of dispatch — the deterministic `now`
/// token threaded through the verb/recall/reward stack. The substrate's time
/// fields (`filed_at`, `event_time`) and every temporal interval are epoch-ms,
/// matching the sub-second precision Swift's `Date` carries, so the two ports
/// store and score byte-identically. Lenses that take `now: i64` call this;
/// tests inject fixed values through the clock seam `bench_clock_now`.
///
/// In production this is the true wall clock. In benchmark replay mode,
/// callers should use `bench_clock_now()` instead — it returns a pinned
/// deterministic value when `MOOT_BENCH_EPOCH_NOW` is set.
pub fn wall_now() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}
