pub const QUIET_SECONDS: i64 = 30;
pub const MAX_WAIT_SECONDS: i64 = 600;
pub const BACKOFF_BASE_SECONDS: i64 = 30;
pub const BACKOFF_CAP_SECONDS: i64 = 3600;
pub const FACT_CHANGE_COUNTER_KEY: &str = "geniuslocuskit.duty.fact_change_counter";

pub fn backoff_wait_millis(passes: u32) -> i64 {
    let seconds = if passes >= 7 { BACKOFF_CAP_SECONDS } else { (BACKOFF_BASE_SECONDS << passes).min(BACKOFF_CAP_SECONDS) };
    seconds * 1000
}

pub fn idle_start_allows(last_left_millis: Option<i64>, queued_at_millis: Option<i64>, now_millis: i64) -> bool {
    let quiet = match last_left_millis {
        None => true,
        Some(left) => now_millis.saturating_sub(left) >= QUIET_SECONDS * 1000,
    };
    quiet || queued_at_millis.is_some_and(|queued| now_millis.saturating_sub(queued) >= MAX_WAIT_SECONDS * 1000)
}
