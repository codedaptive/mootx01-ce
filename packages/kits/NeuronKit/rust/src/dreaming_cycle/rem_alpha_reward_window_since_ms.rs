use super::rem_alpha_reward_window_since_epoch_ms::rem_alpha_reward_window_since_epoch_ms;
use super::DreamingPolicy;

pub fn rem_alpha_reward_window_since_ms(policy: &DreamingPolicy, now_epoch_secs: f64) -> i64 {
    rem_alpha_reward_window_since_epoch_ms(
        policy,
        substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs),
    )
}
