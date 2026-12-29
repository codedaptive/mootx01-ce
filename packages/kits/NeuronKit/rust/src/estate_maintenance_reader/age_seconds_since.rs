/// Age in seconds, to the millisecond, of a store timestamp at `now_ms`; 0 for one after `now_ms`.
pub(super) fn age_seconds_since(now_ms: i64, stored_epoch_ms: i64) -> f64 {
    now_ms.saturating_sub(stored_epoch_ms).max(0) as f64 / 1000.0
}
