/// The hunt's `filed_after` bound: the previous fire's time when there was one,
/// otherwise `now_ms` less the lookback.
pub(crate) fn scout_filed_after(now_ms: i64, previous_fire_ms: Option<i64>, lookback_ms: i64) -> i64 {
    previous_fire_ms.unwrap_or_else(|| now_ms.saturating_sub(lookback_ms))
}
