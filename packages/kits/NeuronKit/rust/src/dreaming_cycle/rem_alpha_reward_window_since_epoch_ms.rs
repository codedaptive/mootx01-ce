use super::DreamingPolicy;

pub fn rem_alpha_reward_window_since_epoch_ms(policy: &DreamingPolicy, now_epoch_ms: i64) -> i64 {
    now_epoch_ms.saturating_sub(policy.tick_interval_ms)
}
