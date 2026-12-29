//! What an absent `feature_preference.<taskId>` row reads as.

use crate::preferred_worker::FeaturePreference;

impl FeaturePreference {
    /// The preference of a task whose row is absent: disabled for
    /// `fact-extraction`, enabled for every other task.
    pub fn absent(task_id: &str) -> Self {
        Self { enabled: task_id != "fact-extraction", ..Self::enabled(task_id) }
    }
}
