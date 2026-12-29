// dreaming_cycle/reward_source_for_recall_trace_reward_source.rs
//
// `RewardSource` for `RecallTraceRewardSource`.

use super::{RecallTraceItem, RewardSourceKind, RewardSource, RecallTraceRewardSource};

impl RewardSource for RecallTraceRewardSource {
    fn kind(&self) -> RewardSourceKind {
        RewardSourceKind::RecallTrace
    }

    fn reward(&self, item: &RecallTraceItem) -> f32 {
        if item.used {
            1.0
        } else {
            0.0
        }
    }
}
