// training/gate/training_threshold_decision.rs — the gate's verdict: dormant
// or active, with the transition count and threshold it was decided on.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrainingThresholdDecision {
    Dormant {
        transition_count: i64,
        threshold: i64,
    },
    Active {
        transition_count: i64,
        threshold: i64,
    },
}

impl TrainingThresholdDecision {
    pub fn is_active(&self) -> bool {
        matches!(self, TrainingThresholdDecision::Active { .. })
    }

    pub fn transition_count(&self) -> i64 {
        match self {
            TrainingThresholdDecision::Dormant {
                transition_count, ..
            } => *transition_count,
            TrainingThresholdDecision::Active {
                transition_count, ..
            } => *transition_count,
        }
    }

    pub fn threshold(&self) -> i64 {
        match self {
            TrainingThresholdDecision::Dormant { threshold, .. } => *threshold,
            TrainingThresholdDecision::Active { threshold, .. } => *threshold,
        }
    }
}
