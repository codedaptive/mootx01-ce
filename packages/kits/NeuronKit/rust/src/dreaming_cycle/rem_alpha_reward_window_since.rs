use super::rem_alpha_reward_window_since_ms::rem_alpha_reward_window_since_ms;
use super::DreamingPolicy;

pub fn rem_alpha_reward_window_since(policy: &DreamingPolicy, now_epoch_secs: f64) -> f64 {
    rem_alpha_reward_window_since_ms(policy, now_epoch_secs) as f64 / 1000.0
}
