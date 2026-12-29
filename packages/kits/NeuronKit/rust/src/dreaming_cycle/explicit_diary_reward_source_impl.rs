// dreaming_cycle/explicit_diary_reward_source_impl.rs
//
// Inherent impl of `ExplicitDiaryRewardSource`.

use super::{RewardSource, RecallTraceRewardSource, ExplicitDiaryRewardSource};

impl ExplicitDiaryRewardSource {
    /// Construct with a reward map and the default `RecallTraceRewardSource`
    /// fallback.
    pub fn new(rewards_by_target: std::collections::BTreeMap<String, f32>) -> Self {
        Self {
            rewards_by_target,
            fallback: Box::new(RecallTraceRewardSource),
        }
    }

    /// Construct with an explicit fallback source.
    pub fn with_fallback(
        rewards_by_target: std::collections::BTreeMap<String, f32>,
        fallback: Box<dyn RewardSource + Send + Sync>,
    ) -> Self {
        Self {
            rewards_by_target,
            fallback,
        }
    }
}
