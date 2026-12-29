use std::time::Duration;
use super::EXCHANGE_GRACE;

/// The watchdog of one exchange: the time left to the request's deadline plus
/// `EXCHANGE_GRACE`, so the engine's own deadline check answers first and the
/// child is not killed mid-generation; `fallback` when the request states no
/// deadline. The time left is capped at a day. The mootai child sizes its
/// watchdogs with this. Swift twin:
/// `MootAIChild.exchangeTimeout`.
pub fn exchange_timeout(deadline_unix_milliseconds: Option<i64>, fallback: Duration, now_millis: i64) -> Duration {
    match deadline_unix_milliseconds {
        None => fallback,
        Some(deadline) => Duration::from_millis(deadline.saturating_sub(now_millis).clamp(0, 86_400_000) as u64)
            + EXCHANGE_GRACE,
    }
}
